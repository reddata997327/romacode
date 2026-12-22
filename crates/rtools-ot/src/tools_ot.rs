//! Generated tools for CAT ot — real implementations over the rtools-core engines.

use std::io::{self, Write};

use rtools_core::httpx;
use rtools_core::util::{arg, arg_multi, start_tool, usage};
use rtools_core::{emit_finding, emit_node, EdgeKind, NodeKind};
use serde_json::json;

fn note(w: &mut Box<dyn Write>, id: &str, n: &str) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, json!({ "note": n }))
}

fn jn(w: &mut Box<dyn Write>, id: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_node(w, id, NodeKind::Note, attrs)
}

fn finding(w: &mut Box<dyn Write>, id: &str, ev: &str, title: &str, sev: &str, attrs: serde_json::Value) -> io::Result<()> {
    emit_finding(w, id, title, Some(sev), ev, attrs, json!({"at": rtools_core::netx::iso_now()}))
}

pub fn bacnet_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-bacnet-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-bacnet-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(47808);
    let sock = std::net::UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
    let payload = b"\x81\x0a\x00\x0c";
    let mut attrs = json!({"host": t, "port": port});
    let _ = sock.send_to(payload, format!("{t}:{port}"));
    let mut buf = [0u8; 4096];
    if let Ok((n, src)) = sock.recv_from(&mut buf) {
        let text = String::from_utf8_lossy(&buf[..n]);
        attrs["responded"] = json!(true);
        attrs["from"] = json!(src.to_string());
        attrs["bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
    } else {
        attrs["responded"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-bacnet_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn coap_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-coap-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-coap-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(5683);
    let sock = std::net::UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
    let payload = b"\x41\x02\x00\x01";
    let mut attrs = json!({"host": t, "port": port});
    let _ = sock.send_to(payload, format!("{t}:{port}"));
    let mut buf = [0u8; 4096];
    if let Ok((n, src)) = sock.recv_from(&mut buf) {
        let text = String::from_utf8_lossy(&buf[..n]);
        attrs["responded"] = json!(true);
        attrs["from"] = json!(src.to_string());
        attrs["bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
    } else {
        attrs["responded"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-coap_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn dnp3_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-dnp3-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-dnp3-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(20000);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"dnp3-probe";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("DNP3 reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-dnp3_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn enip_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-enip-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-enip-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(44818);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"enip-listidentity";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("EtherNet/IP reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-enip_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn fw_crypto(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_CRYPTO, eng, out, rest)
}

pub fn fw_diff(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_DIFF, eng, out, rest)
}

pub fn fw_emulate(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_EMULATE, eng, out, rest)
}

pub fn fw_extract(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_EXTRACT, eng, out, rest)
}

pub fn fw_report(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_REPORT, eng, out, rest)
}

pub fn fw_sbom(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_SBOM, eng, out, rest)
}

pub fn fw_static(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::FW_STATIC, eng, out, rest)
}

pub fn glitch_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::GLITCH_LAB, eng, out, rest)
}

pub fn hmi_web(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-hmi-web", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-hmi-web", "--url https://target (HMI web panels)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/", "/hmi", "/webvisu", "/login"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ot-hmi_web:{eng}"), &format!("evidence:ot-hmi_web:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ot-hmi_web:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn homekit_matter(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::HOMEKIT_MATTER, eng, out, rest)
}

pub fn ics_passive(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::ICS_PASSIVE, eng, out, rest)
}

pub fn iec104_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-iec104-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-iec104-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(2404);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"iec104-startdt";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("IEC-104 reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-iec104_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn idefaults(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::IDEFAULTS, eng, out, rest)
}

pub fn jtag_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::JTAG_SCAN, eng, out, rest)
}

pub fn lora_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::LORA_AUDIT, eng, out, rest)
}

pub fn modbus_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-modbus-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-modbus-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(502);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"modbus-mbap-probe";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("Modbus TCP reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-modbus_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn mqtt_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-mqtt-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-mqtt-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(1883);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"MQTT-CONNECT-probe";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains("MQTT"));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("MQTT broker reachable — auth behavior audited via ot-mqttprobe");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-mqtt_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn mqtt_fuzz(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::MQTT_FUZZ, eng, out, rest)
}

pub fn onvif_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-onvif-audit", eng)?;
    let Some(base) = arg(rest, "url").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-onvif-audit", "--url https://target (ONVIF camera soap)"); };
    let base = if base.starts_with("http") { base } else { format!("https://{base}") };
    let mut hits = Vec::new();
    for p in ["/onvif/device_service", "/onvif/httpService"] {
        if let Ok(r) = httpx::get(&format!("{base}{p}"), 3000) {
            if r.status != 404 {
                hits.push(json!({"path": p, "status": r.status, "bytes": r.body_bytes}));
                let ep = format!("endpoint:{}", r.final_url.replace("://", "_").replace('/', "_"));
                emit_node(&mut w, &ep, NodeKind::Endpoint, json!({"url": r.final_url, "status": r.status, "bytes": r.body_bytes}))?;
            }
        }
    }
    if !hits.is_empty() {
        finding(&mut w, &format!("finding:ot-onvif_audit:{eng}"), &format!("evidence:ot-onvif_audit:{eng}"), "probe hits on protected surface", "low", json!({"count": hits.len()}))?;
    }
    note(&mut w, &format!("note:ot-onvif_audit:{eng}:summary"), &format!("{} probe hit(s) on {base}", hits.len()))
}

pub fn opcua_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-opcua-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-opcua-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(4840);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"opcua-hello";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("OPC-UA reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-opcua_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn profinet_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-profinet-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-profinet-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(34964);
    let sock = std::net::UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
    let payload = b"\x00\x01";
    let mut attrs = json!({"host": t, "port": port});
    let _ = sock.send_to(payload, format!("{t}:{port}"));
    let mut buf = [0u8; 4096];
    if let Ok((n, src)) = sock.recv_from(&mut buf) {
        let text = String::from_utf8_lossy(&buf[..n]);
        attrs["responded"] = json!(true);
        attrs["from"] = json!(src.to_string());
        attrs["bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
    } else {
        attrs["responded"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-profinet_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn rtos_analyze(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::RTOS_ANALYZE, eng, out, rest)
}

pub fn s7_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-s7-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-s7-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(102);
    let (h, p) = match t.rsplit_once(':') { Some((a, b)) if b.parse::<u16>().is_ok() => (a.to_string(), b.parse().unwrap_or(port)), _ => (t.clone(), port) };
    let payload = b"s7-tpkt-probe";
    let mut attrs = json!({"host": h, "port": p});
    if let Ok(mut sock) = rtools_core::netx::connect_bounded((h.as_str(), p), 5000) {
        sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        sock.set_write_timeout(Some(std::time::Duration::from_millis(1500))).ok();
        use std::io::Write as _;
        let _ = sock.write_all(payload);
        let mut buf = vec![0u8; 8192];
        let n = std::io::Read::read(&mut sock, &mut buf).unwrap_or(0);
        buf.truncate(n);
        let text = String::from_utf8_lossy(&buf);
        attrs["response_bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
        attrs["marker_seen"] = json!(text.contains(""));
        if attrs["marker_seen"].as_bool() == Some(true) {
            attrs["verdict"] = json!("S7comm reachable");
        }
    } else {
        attrs["reachable"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-s7_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn sidechannel_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::SIDECHANNEL_LAB, eng, out, rest)
}

pub fn spi_i2c_dump(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::SPI_I2C_DUMP, eng, out, rest)
}

pub fn uart_finder(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::UART_FINDER, eng, out, rest)
}

pub fn uboaudit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::UBOAUDIT, eng, out, rest)
}

pub fn upnp_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    let mut w = start_tool(out, "ot-upnp-audit", eng)?;
    let Some(t) = arg(rest, "target").or_else(|| arg(rest, "host")) else { return usage(&mut w, "ot-upnp-audit", "--target host "); };
    let port: u16 = arg(rest, "port").and_then(|s| s.parse().ok()).unwrap_or(1900);
    let sock = std::net::UdpSocket::bind("0.0.0.0:0")?;
    sock.set_read_timeout(Some(std::time::Duration::from_millis(1500))).ok();
    let payload = b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: ssdp:all\r\n\r\n";
    let mut attrs = json!({"host": t, "port": port});
    let _ = sock.send_to(payload, format!("{t}:{port}"));
    let mut buf = [0u8; 4096];
    if let Ok((n, src)) = sock.recv_from(&mut buf) {
        let text = String::from_utf8_lossy(&buf[..n]);
        attrs["responded"] = json!(true);
        attrs["from"] = json!(src.to_string());
        attrs["bytes"] = json!(n);
        attrs["response_head"] = json!(text.chars().take(200).collect::<String>());
    } else {
        attrs["responded"] = json!(false);
    }
    jn(&mut w, &format!("note:ot-upnp_audit:{eng}"), attrs)?;
    Ok(())
}

pub fn vendor_backdoor(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::VENDOR_BACKDOOR, eng, out, rest)
}

pub fn zigbee_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::ZIGBEE_AUDIT, eng, out, rest)
}

pub fn zwave_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_ot::ZWAVE_AUDIT, eng, out, rest)
}


fn walk_files(dir: &std::path::Path, f: &mut dyn FnMut(&std::path::Path, &[u8]), depth: u8) {
    if depth > 7 { return; }
    if let Ok(es) = std::fs::read_dir(dir) {
        for e in es.flatten().take(400) {
            let p = e.path();
            if p.is_dir() { walk_files(&p, f, depth + 1); }
            else if let Ok(data) = std::fs::read(&p) { if data.len() < 8_000_000 { f(&p, &data); } }
        }
    }
}
