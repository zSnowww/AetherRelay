import { useState, useCallback, useEffect, useRef } from "react";
import { desktopApi } from "../api";
import type { MirrorState } from "../types";

export function useMirror() {
  const [mirror, update] = useState<MirrorState>({ running: false, pid: null, serial: null });
  const [hasExitedUnexpectedly, setHasExitedUnexpectedly] = useState(false);
  const current = useRef(mirror);
  const revision = useRef(0);
  const changing = useRef(false);

  const accept = useCallback((state: MirrorState) => {
    const old = current.current;
    if (state.running === old.running && state.pid === old.pid && state.serial === old.serial) return;
    current.current = state;
    update(state);
  }, []);

  const syncMirrorState = useCallback(async () => {
    if (changing.current) return;
    const request = ++revision.current;
    const state = await desktopApi.state();
    if (request !== revision.current) return;
    if (current.current.running && !state.running) setHasExitedUnexpectedly(true);
    accept(state);
  }, [accept]);

  // Invalidate reads already in flight before starting or stopping scrcpy.
  const changeMirror = useCallback(
    async (command: () => Promise<MirrorState>) => {
      changing.current = true;
      revision.current++;
      try {
        const state = await command();
        setHasExitedUnexpectedly(false);
        accept(state);
        return state;
      } finally {
        changing.current = false;
      }
    },
    [accept],
  );

  useEffect(() => {
    const refresh = () => {
      void syncMirrorState().catch(() => {});
    };
    window.addEventListener("focus", refresh);
    const timer = mirror.running ? window.setInterval(refresh, 750) : undefined;
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", refresh);
    };
  }, [mirror.running, syncMirrorState]);

  return { mirror, changeMirror, syncMirrorState, hasExitedUnexpectedly, setHasExitedUnexpectedly };
}
