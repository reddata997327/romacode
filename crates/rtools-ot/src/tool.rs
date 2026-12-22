use crate::roster::TOOLS;
use crate::tools_ot;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ot-bacnet-audit" => tools_ot::bacnet_audit(eng, out, rest),
        "ot-coap-audit" => tools_ot::coap_audit(eng, out, rest),
        "ot-dnp3-audit" => tools_ot::dnp3_audit(eng, out, rest),
        "ot-enip-audit" => tools_ot::enip_audit(eng, out, rest),
        "ot-fw-crypto" => tools_ot::fw_crypto(eng, out, rest),
        "ot-fw-diff" => tools_ot::fw_diff(eng, out, rest),
        "ot-fw-emulate" => tools_ot::fw_emulate(eng, out, rest),
        "ot-fw-extract" => tools_ot::fw_extract(eng, out, rest),
        "ot-fw-report" => tools_ot::fw_report(eng, out, rest),
        "ot-fw-sbom" => tools_ot::fw_sbom(eng, out, rest),
        "ot-fw-static" => tools_ot::fw_static(eng, out, rest),
        "ot-glitch-lab" => tools_ot::glitch_lab(eng, out, rest),
        "ot-hmi-web" => tools_ot::hmi_web(eng, out, rest),
        "ot-homekit-matter" => tools_ot::homekit_matter(eng, out, rest),
        "ot-ics-passive" => tools_ot::ics_passive(eng, out, rest),
        "ot-iec104-audit" => tools_ot::iec104_audit(eng, out, rest),
        "ot-iot-defaults" => tools_ot::idefaults(eng, out, rest),
        "ot-jtag-scan" => tools_ot::jtag_scan(eng, out, rest),
        "ot-lora-audit" => tools_ot::lora_audit(eng, out, rest),
        "ot-modbus-audit" => tools_ot::modbus_audit(eng, out, rest),
        "ot-mqtt-audit" => tools_ot::mqtt_audit(eng, out, rest),
        "ot-mqtt-fuzz" => tools_ot::mqtt_fuzz(eng, out, rest),
        "ot-onvif-audit" => tools_ot::onvif_audit(eng, out, rest),
        "ot-opcua-audit" => tools_ot::opcua_audit(eng, out, rest),
        "ot-profinet-audit" => tools_ot::profinet_audit(eng, out, rest),
        "ot-rtos-analyze" => tools_ot::rtos_analyze(eng, out, rest),
        "ot-s7-audit" => tools_ot::s7_audit(eng, out, rest),
        "ot-sidechannel-lab" => tools_ot::sidechannel_lab(eng, out, rest),
        "ot-spi-i2c-dump" => tools_ot::spi_i2c_dump(eng, out, rest),
        "ot-uart-finder" => tools_ot::uart_finder(eng, out, rest),
        "ot-uboot-audit" => tools_ot::uboaudit(eng, out, rest),
        "ot-upnp-audit" => tools_ot::upnp_audit(eng, out, rest),
        "ot-vendor-backdoor" => tools_ot::vendor_backdoor(eng, out, rest),
        "ot-zigbee-audit" => tools_ot::zigbee_audit(eng, out, rest),
        "ot-zwave-audit" => tools_ot::zwave_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
