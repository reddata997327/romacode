use crate::roster::TOOLS;
use crate::tools_mb;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "mb-apk-dynamic" => tools_mb::apk_dynamic(eng, out, rest),
        "mb-apk-pinning" => tools_mb::apk_pinning(eng, out, rest),
        "mb-apk-repack-lab" => tools_mb::apk_repack_lab(eng, out, rest),
        "mb-apk-secrets" => tools_mb::apk_secrets(eng, out, rest),
        "mb-apk-static" => tools_mb::apk_static(eng, out, rest),
        "mb-apk-taint" => tools_mb::apk_taint(eng, out, rest),
        "mb-appclip-ext" => tools_mb::appclip_ext(eng, out, rest),
        "mb-clipboard-sensor" => tools_mb::clipboard_sensor(eng, out, rest),
        "mb-config-audit" => tools_mb::config_audit(eng, out, rest),
        "mb-deeplink-fuzz" => tools_mb::deeplink_fuzz(eng, out, rest),
        "mb-desktop-ipc" => tools_mb::desktop_ipc(eng, out, rest),
        "mb-desktop-static" => tools_mb::desktop_static(eng, out, rest),
        "mb-dex-decompile" => tools_mb::dex_decompile(eng, out, rest),
        "mb-dotnet-client" => tools_mb::dotnet_client(eng, out, rest),
        "mb-electron-audit" => tools_mb::electron_audit(eng, out, rest),
        "mb-frida-class-rust" => tools_mb::frida_class_rust(eng, out, rest),
        "mb-fs-monitor" => tools_mb::fs_monitor(eng, out, rest),
        "mb-ios-dynamic" => tools_mb::ios_dynamic(eng, out, rest),
        "mb-ios-pinning" => tools_mb::ios_pinning(eng, out, rest),
        "mb-ios-privacy" => tools_mb::ios_privacy(eng, out, rest),
        "mb-ios-secrets" => tools_mb::ios_secrets(eng, out, rest),
        "mb-ipa-static" => tools_mb::ipa_static(eng, out, rest),
        "mb-ipc-attack" => tools_mb::ipc_attack(eng, out, rest),
        "mb-jailbreak-detect" => tools_mb::jailbreak_detect(eng, out, rest),
        "mb-java-client" => tools_mb::java_client(eng, out, rest),
        "mb-keychain-audit" => tools_mb::keychain_audit(eng, out, rest),
        "mb-macho-analyze" => tools_mb::macho_analyze(eng, out, rest),
        "mb-manifest-audit" => tools_mb::manifest_audit(eng, out, rest),
        "mb-method-trace" => tools_mb::method_trace(eng, out, rest),
        "mb-native-scan" => tools_mb::native_scan(eng, out, rest),
        "mb-playstore-intel" => tools_mb::playstore_intel(eng, out, rest),
        "mb-protocol-client" => tools_mb::protocol_client(eng, out, rest),
        "mb-update-audit" => tools_mb::update_audit(eng, out, rest),
        "mb-urlscheme" => tools_mb::urlscheme(eng, out, rest),
        "mb-webview-audit" => tools_mb::webview_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
