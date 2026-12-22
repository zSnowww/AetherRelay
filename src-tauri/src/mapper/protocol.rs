//! scrcpy binary control protocol for touch injection, pointer slot cooldown,
//! and in-place coalescing ACTION_MOVE queue.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Condvar, Mutex},
    time::{Duration, Instant},
};

pub(crate) const TYPE_INJECT_TOUCH_EVENT: u8 = 2;
pub(crate) const ACTION_DOWN: u8 = 0;
pub(crate) const ACTION_UP: u8 = 1;
pub(crate) const ACTION_MOVE: u8 = 2;

pub(crate) const BUTTON_PRIMARY: i32 = 1;
pub(crate) const PRESSURE_FULL: u16 = 0xFFFF;

/// Cooldown before reusing a released pointer ID so engines like Unity do not
/// merge two rapid button taps into a single phantom camera swipe.
pub(crate) const POINTER_REUSE_COOLDOWN: Duration = Duration::from_millis(100);
pub(crate) const MAX_POINTER_SLOTS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TouchPacket {
    pub(crate) action: u8,
    pub(crate) pointer_id: u64,
    pub(crate) bytes: [u8; 32],
}

/// Encode a scrcpy `INJECT_TOUCH_EVENT` (32 bytes big-endian).
/// `subpixel_scale` is `1` for stock `scrcpy-server` and `16` for patched `pf=16` servers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_inject_touch_event(
    action: u8,
    pointer_id: u64,
    x_px: f32,
    y_px: f32,
    screen_w: u16,
    screen_h: u16,
    subpixel_scale: i32,
) -> TouchPacket {
    let scale = subpixel_scale.max(1) as f32;
    let max_x = (screen_w as f32 * scale).max(0.0);
    let max_y = (screen_h as f32 * scale).max(0.0);
    let x = (x_px * scale).round().clamp(0.0, max_x) as i32;
    let y = (y_px * scale).round().clamp(0.0, max_y) as i32;

    let (pressure, action_button, buttons) = if action == ACTION_UP {
        (0u16, BUTTON_PRIMARY, 0i32)
    } else {
        (PRESSURE_FULL, BUTTON_PRIMARY, BUTTON_PRIMARY)
    };

    let mut buf = [0u8; 32];
    buf[0] = TYPE_INJECT_TOUCH_EVENT;
    buf[1] = action;
    buf[2..10].copy_from_slice(&pointer_id.to_be_bytes());
    buf[10..14].copy_from_slice(&x.to_be_bytes());
    buf[14..18].copy_from_slice(&y.to_be_bytes());
    buf[18..20].copy_from_slice(&screen_w.to_be_bytes());
    buf[20..22].copy_from_slice(&screen_h.to_be_bytes());
    buf[22..24].copy_from_slice(&pressure.to_be_bytes());
    buf[24..28].copy_from_slice(&action_button.to_be_bytes());
    buf[28..32].copy_from_slice(&buttons.to_be_bytes());

    TouchPacket {
        action,
        pointer_id,
        bytes: buf,
    }
}

/// Manages virtual finger IDs with a 100 ms reuse cooldown after release.
pub(crate) struct PointerAllocator {
    in_use: [bool; MAX_POINTER_SLOTS],
    released_at: [Option<Instant>; MAX_POINTER_SLOTS],
    cooldown: Duration,
}

impl Default for PointerAllocator {
    fn default() -> Self {
        Self::new(POINTER_REUSE_COOLDOWN)
    }
}

impl PointerAllocator {
    pub(crate) fn new(cooldown: Duration) -> Self {
        Self {
            in_use: [false; MAX_POINTER_SLOTS],
            released_at: [None; MAX_POINTER_SLOTS],
            cooldown,
        }
    }

    pub(crate) fn acquire(&mut self, now: Instant) -> Option<u64> {
        // Prefer slots whose cooldown has elapsed.
        for slot in 0..MAX_POINTER_SLOTS {
            if self.in_use[slot] {
                continue;
            }
            let ready = match self.released_at[slot] {
                None => true,
                Some(t) => now.saturating_duration_since(t) >= self.cooldown,
            };
            if ready {
                self.in_use[slot] = true;
                self.released_at[slot] = None;
                return Some(slot as u64);
            }
        }
        // If all free slots are cooling down, pick the oldest released one.
        let oldest = (0..MAX_POINTER_SLOTS)
            .filter(|&s| !self.in_use[s])
            .min_by_key(|&s| self.released_at[s]);
        if let Some(slot) = oldest {
            self.in_use[slot] = true;
            self.released_at[slot] = None;
            return Some(slot as u64);
        }
        None
    }

    pub(crate) fn release(&mut self, pointer_id: u64, now: Instant) {
        let slot = pointer_id as usize;
        if slot < MAX_POINTER_SLOTS {
            self.in_use[slot] = false;
            self.released_at[slot] = Some(now);
        }
    }

    pub(crate) fn active_ids(&self) -> Vec<u64> {
        (0..MAX_POINTER_SLOTS)
            .filter(|&s| self.in_use[s])
            .map(|s| s as u64)
            .collect()
    }
}

struct QueueInner {
    items: VecDeque<TouchPacket>,
    /// Tracks the sequence index of the latest pending ACTION_MOVE per pointer.
    move_seq: HashMap<u64, u64>,
    next_seq: u64,
    closed: bool,
}

/// Thread-safe queue that coalesces consecutive pending ACTION_MOVE packets
/// for the same pointer in place while never dropping DOWN or UP events.
pub(crate) struct TouchQueue {
    inner: Mutex<(QueueInner, VecDeque<u64>)>,
    cvar: Condvar,
}

impl Default for TouchQueue {
    fn default() -> Self {
        Self {
            inner: Mutex::new((
                QueueInner {
                    items: VecDeque::with_capacity(64),
                    move_seq: HashMap::new(),
                    next_seq: 0,
                    closed: false,
                },
                VecDeque::with_capacity(64),
            )),
            cvar: Condvar::new(),
        }
    }
}

impl TouchQueue {
    pub(crate) fn push(&self, packet: TouchPacket) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let (q, seqs) = &mut *guard;
        if q.closed {
            return;
        }
        if packet.action == ACTION_MOVE {
            if let Some(&existing_seq) = q.move_seq.get(&packet.pointer_id) {
                if let Some(pos) = seqs.iter().position(|&s| s == existing_seq) {
                    q.items[pos] = packet;
                    return;
                }
            }
            let seq = q.next_seq;
            q.next_seq = q.next_seq.wrapping_add(1);
            q.move_seq.insert(packet.pointer_id, seq);
            q.items.push_back(packet);
            seqs.push_back(seq);
        } else {
            // DOWN/UP breaks move coalescing for this pointer so order is preserved.
            q.move_seq.remove(&packet.pointer_id);
            let seq = q.next_seq;
            q.next_seq = q.next_seq.wrapping_add(1);
            q.items.push_back(packet);
            seqs.push_back(seq);
        }
        self.cvar.notify_one();
    }

    pub(crate) fn pop_blocking(&self) -> Option<TouchPacket> {
        let mut guard = self.inner.lock().ok()?;
        loop {
            if let Some(packet) = guard.0.items.pop_front() {
                let seq = guard.1.pop_front();
                if packet.action == ACTION_MOVE {
                    if let (Some(seq), Some(&mapped)) = (seq, guard.0.move_seq.get(&packet.pointer_id))
                    {
                        if mapped == seq {
                            guard.0.move_seq.remove(&packet.pointer_id);
                        }
                    }
                }
                return Some(packet);
            }
            if guard.0.closed {
                return None;
            }
            guard = self.cvar.wait(guard).ok()?;
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.inner.lock().map(|g| g.0.items.len()).unwrap_or(0)
    }

    pub(crate) fn close(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.0.closed = true;
            self.cvar.notify_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_32_byte_touch_packet_big_endian() {
        let down = encode_inject_touch_event(ACTION_DOWN, 7, 120.0, 240.0, 2400, 1080, 1);
        assert_eq!(down.bytes[0], TYPE_INJECT_TOUCH_EVENT);
        assert_eq!(down.bytes[1], ACTION_DOWN);
        assert_eq!(u64::from_be_bytes(down.bytes[2..10].try_into().unwrap()), 7);
        assert_eq!(i32::from_be_bytes(down.bytes[10..14].try_into().unwrap()), 120);
        assert_eq!(i32::from_be_bytes(down.bytes[14..18].try_into().unwrap()), 240);
        assert_eq!(u16::from_be_bytes(down.bytes[18..20].try_into().unwrap()), 2400);
        assert_eq!(u16::from_be_bytes(down.bytes[20..22].try_into().unwrap()), 1080);
        assert_eq!(u16::from_be_bytes(down.bytes[22..24].try_into().unwrap()), PRESSURE_FULL);
        assert_eq!(i32::from_be_bytes(down.bytes[28..32].try_into().unwrap()), BUTTON_PRIMARY);

        let scaled = encode_inject_touch_event(ACTION_MOVE, 3, 10.5, 20.25, 1000, 500, 16);
        assert_eq!(i32::from_be_bytes(scaled.bytes[10..14].try_into().unwrap()), 168);
        assert_eq!(i32::from_be_bytes(scaled.bytes[14..18].try_into().unwrap()), 324);

        let up = encode_inject_touch_event(ACTION_UP, 7, 120.0, 240.0, 2400, 1080, 1);
        assert_eq!(u16::from_be_bytes(up.bytes[22..24].try_into().unwrap()), 0);
        assert_eq!(i32::from_be_bytes(up.bytes[28..32].try_into().unwrap()), 0);
    }

    #[test]
    fn pointer_allocator_respects_cooldown() {
        let mut alloc = PointerAllocator::new(Duration::from_millis(100));
        let t0 = Instant::now();
        let p0 = alloc.acquire(t0).unwrap();
        assert_eq!(p0, 0);
        alloc.release(p0, t0);
        // Immediately after release, slot 0 is cooling down so slot 1 is picked.
        let p1 = alloc.acquire(t0 + Duration::from_millis(10)).unwrap();
        assert_eq!(p1, 1);
        alloc.release(p1, t0 + Duration::from_millis(10));
        // After cooldown elapses, slot 0 becomes eligible again.
        let p2 = alloc.acquire(t0 + Duration::from_millis(150)).unwrap();
        assert_eq!(p2, 0);
    }

    #[test]
    fn touch_queue_coalesces_moves_in_place_without_dropping_down_up() {
        let q = TouchQueue::default();
        q.push(encode_inject_touch_event(ACTION_DOWN, 1, 10.0, 10.0, 100, 100, 1));
        q.push(encode_inject_touch_event(ACTION_MOVE, 1, 20.0, 20.0, 100, 100, 1));
        q.push(encode_inject_touch_event(ACTION_MOVE, 1, 30.0, 40.0, 100, 100, 1));
        q.push(encode_inject_touch_event(ACTION_UP, 1, 30.0, 40.0, 100, 100, 1));
        assert_eq!(q.len(), 3);
        let p_down = q.pop_blocking().unwrap();
        let p_move = q.pop_blocking().unwrap();
        let p_up = q.pop_blocking().unwrap();
        assert_eq!(p_down.action, ACTION_DOWN);
        assert_eq!(p_move.action, ACTION_MOVE);
        assert_eq!(i32::from_be_bytes(p_move.bytes[10..14].try_into().unwrap()), 30);
        assert_eq!(i32::from_be_bytes(p_move.bytes[14..18].try_into().unwrap()), 40);
        assert_eq!(p_up.action, ACTION_UP);
    }
}
