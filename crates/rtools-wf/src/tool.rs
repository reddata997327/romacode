use crate::roster::TOOLS;
use crate::tools_wf;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "wf-badge-clone-lab" => tools_wf::badge_clone_lab(eng, out, rest),
        "wf-ble-discover" => tools_wf::ble_discover(eng, out, rest),
        "wf-ble-gatt" => tools_wf::ble_gatt(eng, out, rest),
        "wf-ble-mesh" => tools_wf::ble_mesh(eng, out, rest),
        "wf-ble-mitm-lab" => tools_wf::ble_mitm_lab(eng, out, rest),
        "wf-ble-pair-audit" => tools_wf::ble_pair_audit(eng, out, rest),
        "wf-ble-track" => tools_wf::ble_track(eng, out, rest),
        "wf-bt-discover" => tools_wf::bt_discover(eng, out, rest),
        "wf-bt-vuln" => tools_wf::bt_vuln(eng, out, rest),
        "wf-channel-map" => tools_wf::channel_map(eng, out, rest),
        "wf-desfire-audit" => tools_wf::desfire_audit(eng, out, rest),
        "wf-discover" => tools_wf::discover(eng, out, rest),
        "wf-drift-mon" => tools_wf::drift_mon(eng, out, rest),
        "wf-eap-audit" => tools_wf::eap_audit(eng, out, rest),
        "wf-evil-twin-lab" => tools_wf::evil_twin_lab(eng, out, rest),
        "wf-handshake-cap" => tools_wf::handshake_cap(eng, out, rest),
        "wf-hidden-ssid" => tools_wf::hidden_ssid(eng, out, rest),
        "wf-ism-decode" => tools_wf::ism_decode(eng, out, rest),
        "wf-krack-class" => tools_wf::krack_class(eng, out, rest),
        "wf-mifare-audit" => tools_wf::mifare_audit(eng, out, rest),
        "wf-nfc-data" => tools_wf::nfc_data(eng, out, rest),
        "wf-pinfish" => tools_wf::pinfish(eng, out, rest),
        "wf-pmkid" => tools_wf::pmkid(eng, out, rest),
        "wf-pocsag-flex" => tools_wf::pocsag_flex(eng, out, rest),
        "wf-replay-lab" => tools_wf::replay_lab(eng, out, rest),
        "wf-rfid-discover" => tools_wf::rfid_discover(eng, out, rest),
        "wf-roaming-audit" => tools_wf::roaming_audit(eng, out, rest),
        "wf-sdr-scan" => tools_wf::sdr_scan(eng, out, rest),
        "wf-tpms-audit" => tools_wf::tpms_audit(eng, out, rest),
        "wf-wps-audit" => tools_wf::wps_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
