//! Wireless ADB (Android 11+ pairing, mDNS discovery, TCP/IP 5555) and server maintenance.

use crate::device::command_error;
use crate::errors;
use crate::tools::{hidden_command, resolve_tool};
use crate::types::MdnsDevice;
use std::{thread, time::Duration};
use tauri::AppHandle;

fn validate_endpoint(endpoint: &str) -> Result<String, String> {
    let trimmed = endpoint.trim();
    if trimmed.is_empty()
        || trimmed.contains(char::is_whitespace)
        || trimmed.starts_with('-')
        || !trimmed.contains(':')
    {
        return Err(errors::detail(errors::INVALID_INPUT, "host:port"));
    }
    let (host, port) = trimmed
        .rsplit_once(':')
        .ok_or_else(|| errors::detail(errors::INVALID_INPUT, "host:port"))?;
    let host_ok = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '[' | ']' | ':'));
    let port_ok = port.parse::<u16>().map(|p| p > 0).unwrap_or(false);
    if !host_ok || !port_ok {
        return Err(errors::detail(errors::INVALID_INPUT, "host:port"));
    }
    Ok(trimmed.to_string())
}

pub(crate) fn parse_mdns_services(stdout: &str) -> Vec<MdnsDevice> {
    let mut devices = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("List of") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let name = parts[0].to_string();
        let service_type = parts[1].to_string();
        let endpoint = parts[2].to_string();
        if !service_type.contains("_adb-tls-pairing._tcp")
            && !service_type.contains("_adb-tls-connect._tcp")
        {
            continue;
        }
        devices.push(MdnsDevice {
            name,
            service_type,
            endpoint,
        });
    }
    devices
}

pub(crate) fn parse_wifi_ipv4(stdout: &str) -> Option<String> {
    // Handles both `ip -4 addr show wlan0` ("inet 192.168.1.42/24 ...")
    // and `ip route` ("... src 192.168.1.42 ...").
    for line in stdout.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        for (idx, token) in tokens.iter().enumerate() {
            if (*token == "inet" || *token == "src") && idx + 1 < tokens.len() {
                let candidate = tokens[idx + 1].split('/').next().unwrap_or("");
                if !candidate.is_empty()
                    && !candidate.starts_with("127.")
                    && candidate.split('.').count() == 4
                    && candidate.split('.').all(|o| o.parse::<u8>().is_ok())
                {
                    return Some(candidate.to_string());
                }
            }
        }
    }
    None
}

#[tauri::command(async)]
pub(crate) fn adb_list_mdns_services(app: AppHandle) -> Result<Vec<MdnsDevice>, String> {
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let output = hidden_command(adb)
        .args(["mdns", "services"])
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    if !output.status.success() {
        return Err(errors::detail(
            errors::WIRELESS_FAILED,
            command_error(&output),
        ));
    }
    Ok(parse_mdns_services(&String::from_utf8_lossy(&output.stdout)))
}

#[tauri::command(async)]
pub(crate) fn adb_pair(endpoint: String, code: String, app: AppHandle) -> Result<String, String> {
    let endpoint = validate_endpoint(&endpoint)?;
    let code = code.trim();
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err(errors::detail(errors::INVALID_INPUT, "pairing code"));
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let output = hidden_command(adb)
        .args(["pair", &endpoint, code])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let lower = stdout.to_ascii_lowercase();
    if !output.status.success() || lower.contains("failed") || lower.contains("error") {
        let msg = if stdout.is_empty() {
            command_error(&output)
        } else {
            stdout
        };
        return Err(errors::detail(errors::WIRELESS_FAILED, msg));
    }
    Ok(stdout)
}

#[tauri::command(async)]
pub(crate) fn adb_connect(endpoint: String, app: AppHandle) -> Result<String, String> {
    let endpoint = validate_endpoint(&endpoint)?;
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let output = hidden_command(adb)
        .args(["connect", &endpoint])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let lower = stdout.to_ascii_lowercase();
    if !output.status.success()
        || lower.contains("failed")
        || lower.contains("unable")
        || lower.contains("cannot")
    {
        let msg = if stdout.is_empty() {
            command_error(&output)
        } else {
            stdout
        };
        return Err(errors::detail(errors::WIRELESS_FAILED, msg));
    }
    Ok(stdout)
}

#[tauri::command(async)]
pub(crate) fn adb_disconnect(endpoint: String, app: AppHandle) -> Result<String, String> {
    let endpoint = validate_endpoint(&endpoint)?;
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let output = hidden_command(adb)
        .args(["disconnect", &endpoint])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    if !output.status.success() {
        return Err(errors::detail(
            errors::WIRELESS_FAILED,
            command_error(&output),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[tauri::command(async)]
pub(crate) fn adb_enable_tcpip(
    serial: String,
    port: Option<u16>,
    app: AppHandle,
) -> Result<String, String> {
    if serial.trim().is_empty() {
        return Err(errors::NO_DEVICE.into());
    }
    let port = port.unwrap_or(5555);
    if port < 1024 {
        return Err(errors::detail(errors::INVALID_INPUT, "tcpip port >= 1024"));
    }
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;

    // Read Wi-Fi IP before switching adb transport to TCP/IP.
    let ip_out = hidden_command(&adb)
        .args(["-s", &serial, "shell", "ip -4 addr show wlan0; ip route"])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    let ip = parse_wifi_ipv4(&String::from_utf8_lossy(&ip_out.stdout))
        .ok_or_else(|| errors::detail(errors::WIRELESS_FAILED, "Wi-Fi IPv4 not found"))?;

    let tcpip_out = hidden_command(&adb)
        .args(["-s", &serial, "tcpip", &port.to_string()])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    if !tcpip_out.status.success() {
        return Err(errors::detail(
            errors::WIRELESS_FAILED,
            command_error(&tcpip_out),
        ));
    }

    thread::sleep(Duration::from_millis(1200));
    let endpoint = format!("{ip}:{port}");
    let connect_out = hidden_command(&adb)
        .args(["connect", &endpoint])
        .output()
        .map_err(|e| errors::detail(errors::WIRELESS_FAILED, e))?;
    let stdout = String::from_utf8_lossy(&connect_out.stdout)
        .trim()
        .to_string();
    let lower = stdout.to_ascii_lowercase();
    if !connect_out.status.success() || lower.contains("failed") || lower.contains("unable") {
        let msg = if stdout.is_empty() {
            command_error(&connect_out)
        } else {
            stdout
        };
        return Err(errors::detail(errors::WIRELESS_FAILED, msg));
    }
    Ok(endpoint)
}

#[tauri::command(async)]
pub(crate) fn adb_restart_server(app: AppHandle) -> Result<(), String> {
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let _ = hidden_command(&adb).arg("kill-server").output();
    let start = hidden_command(&adb)
        .arg("start-server")
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    if !start.status.success() {
        return Err(errors::detail(errors::ADB_FAILED, command_error(&start)));
    }
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn adb_reconnect_devices(app: AppHandle) -> Result<(), String> {
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let output = hidden_command(adb)
        .arg("reconnect")
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    if !output.status.success() {
        return Err(errors::detail(errors::ADB_FAILED, command_error(&output)));
    }
    Ok(())
}

/// Probe a foreign ADB server TCP port (e.g. 5037) using `000chost:devices`.
#[tauri::command(async)]
pub(crate) fn adb_list_foreign_devices(port: Option<u16>) -> Vec<String> {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    let port = port.unwrap_or(5037);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(350)) else {
        return Vec::new();
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(350)));
    if stream.write_all(b"000chost:devices").is_err() {
        return Vec::new();
    }
    let mut header = [0u8; 4];
    if stream.read_exact(&mut header).is_err() || &header != b"OKAY" {
        return Vec::new();
    }
    let mut len_buf = [0u8; 4];
    if stream.read_exact(&mut len_buf).is_err() {
        return Vec::new();
    }
    let Ok(len) = usize::from_str_radix(&String::from_utf8_lossy(&len_buf), 16) else {
        return Vec::new();
    };
    let mut body = vec![0u8; len.min(16_384)];
    if stream.read_exact(&mut body).is_err() {
        return Vec::new();
    }
    String::from_utf8_lossy(&body)
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let serial = parts.next()?;
            let state = parts.next()?;
            (state == "device" || state == "unauthorized").then(|| serial.to_string())
        })
        .collect()
}

/// Stop an external ADB server on `foreign_port` and restart our active server.
#[tauri::command(async)]
pub(crate) fn adb_claim_from_foreign_server(
    foreign_port: Option<u16>,
    app: AppHandle,
) -> Result<(), String> {
    let adb = resolve_tool("adb", &app).ok_or(errors::ADB_MISSING)?;
    let port_str = foreign_port.unwrap_or(5037).to_string();
    let _ = hidden_command(&adb)
        .env("ANDROID_ADB_SERVER_PORT", &port_str)
        .arg("kill-server")
        .output();
    let start = hidden_command(&adb)
        .arg("start-server")
        .output()
        .map_err(|e| errors::detail(errors::ADB_FAILED, e))?;
    if !start.status.success() {
        return Err(errors::detail(errors::ADB_FAILED, command_error(&start)));
    }
    Ok(())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mdns_services_filters_adb_tls_entries() {
        let sample = "List of discovered mdns services\n\
                      adb-ABC123-xyz\t_adb-tls-pairing._tcp.\t192.168.1.42:37123\n\
                      adb-ABC123-xyz\t_adb-tls-connect._tcp.\t192.168.1.42:41234\n\
                      printer-1\t_ipp._tcp.\t192.168.1.99:631\n";
        let found = parse_mdns_services(sample);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].endpoint, "192.168.1.42:37123");
        assert!(found[0].service_type.contains("pairing"));
        assert_eq!(found[1].endpoint, "192.168.1.42:41234");
    }

    #[test]
    fn parse_wifi_ipv4_extracts_non_loopback_address() {
        let addr = "2: wlan0: <BROADCAST,MULTICAST,UP>\n    inet 192.168.0.55/24 brd 192.168.0.255 scope global wlan0\n";
        assert_eq!(parse_wifi_ipv4(addr).as_deref(), Some("192.168.0.55"));

        let route = "10.0.0.0/24 dev wlan0 proto kernel scope link src 10.0.0.14\n";
        assert_eq!(parse_wifi_ipv4(route).as_deref(), Some("10.0.0.14"));

        let loopback = "inet 127.0.0.1/8 scope host lo\n";
        assert_eq!(parse_wifi_ipv4(loopback), None);
    }

    #[test]
    fn validate_endpoint_rejects_bad_inputs() {
        assert!(validate_endpoint("192.168.1.10:5555").is_ok());
        assert!(validate_endpoint("192.168.1.10").is_err());
        assert!(validate_endpoint("-e;rm -rf /").is_err());
        assert!(validate_endpoint("192.168.1.10:0").is_err());
    }
}
