//! Generated tools for CAT wf — real implementations over the rtools-core engines.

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

pub fn badge_clone_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BADGE_CLONE_LAB, eng, out, rest)
}

pub fn ble_discover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_DISCOVER, eng, out, rest)
}

pub fn ble_gatt(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_GATT, eng, out, rest)
}

pub fn ble_mesh(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_MESH, eng, out, rest)
}

pub fn ble_mitm_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_MITM_LAB, eng, out, rest)
}

pub fn ble_pair_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_PAIR_AUDIT, eng, out, rest)
}

pub fn ble_track(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BLE_TRACK, eng, out, rest)
}

pub fn bt_discover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BT_DISCOVER, eng, out, rest)
}

pub fn bt_vuln(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::BT_VULN, eng, out, rest)
}

pub fn channel_map(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::CHANNEL_MAP, eng, out, rest)
}

pub fn desfire_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::DESFIRE_AUDIT, eng, out, rest)
}

pub fn discover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::DISCOVER, eng, out, rest)
}

pub fn drift_mon(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::DRIFT_MON, eng, out, rest)
}

pub fn eap_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::EAP_AUDIT, eng, out, rest)
}

pub fn evil_twin_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::EVIL_TWIN_LAB, eng, out, rest)
}

pub fn handshake_cap(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::HANDSHAKE_CAP, eng, out, rest)
}

pub fn hidden_ssid(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::HIDDEN_SSID, eng, out, rest)
}

pub fn ism_decode(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::ISM_DECODE, eng, out, rest)
}

pub fn krack_class(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::KRACK_CLASS, eng, out, rest)
}

pub fn mifare_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::MIFARE_AUDIT, eng, out, rest)
}

pub fn nfc_data(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::NFC_DATA, eng, out, rest)
}

pub fn pinfish(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::PINFISH, eng, out, rest)
}

pub fn pmkid(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::PMKID, eng, out, rest)
}

pub fn pocsag_flex(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::POCSAG_FLEX, eng, out, rest)
}

pub fn replay_lab(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::REPLAY_LAB, eng, out, rest)
}

pub fn rfid_discover(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::RFID_DISCOVER, eng, out, rest)
}

pub fn roaming_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::ROAMING_AUDIT, eng, out, rest)
}

pub fn sdr_scan(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::SDR_SCAN, eng, out, rest)
}

pub fn tpms_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::TPMS_AUDIT, eng, out, rest)
}

pub fn wps_audit(eng: &str, out: &Option<String>, rest: &[String]) -> io::Result<()> {
    rtools_core::specx::run(&crate::specs_wf::WPS_AUDIT, eng, out, rest)
}
