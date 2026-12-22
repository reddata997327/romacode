use crate::roster::TOOLS;
use crate::tools_fx;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "fx-antiforensics-detect" => tools_fx::antiforensics_detect(eng, out, rest),
        "fx-apfs-parse" => tools_fx::apfs_parse(eng, out, rest),
        "fx-auditd-hunt" => tools_fx::auditd_hunt(eng, out, rest),
        "fx-auth-log-analyze" => tools_fx::auth_log_analyze(eng, out, rest),
        "fx-browser-forensics" => tools_fx::browser_forensics(eng, out, rest),
        "fx-carve-files" => tools_fx::carve_files(eng, out, rest),
        "fx-cloudlog-hunt" => tools_fx::cloudlog_hunt(eng, out, rest),
        "fx-crash-analyze" => tools_fx::crash_analyze(eng, out, rest),
        "fx-email-forensics" => tools_fx::email_forensics(eng, out, rest),
        "fx-evtx-hunt" => tools_fx::evtx_hunt(eng, out, rest),
        "fx-ext-journal" => tools_fx::ext_journal(eng, out, rest),
        "fx-fs-walk" => tools_fx::fs_walk(eng, out, rest),
        "fx-image-mount" => tools_fx::image_mount(eng, out, rest),
        "fx-linux-mem" => tools_fx::linux_mem(eng, out, rest),
        "fx-lnk-jump" => tools_fx::lnk_jump(eng, out, rest),
        "fx-log-parse" => tools_fx::log_parse(eng, out, rest),
        "fx-mem-creds" => tools_fx::mem_creds(eng, out, rest),
        "fx-mem-inject" => tools_fx::mem_inject(eng, out, rest),
        "fx-mem-malware-hunt" => tools_fx::mem_malware_hunt(eng, out, rest),
        "fx-mem-net" => tools_fx::mem_net(eng, out, rest),
        "fx-mem-parse" => tools_fx::mem_parse(eng, out, rest),
        "fx-mft-parse" => tools_fx::mft_parse(eng, out, rest),
        "fx-mobile-backup" => tools_fx::mobile_backup(eng, out, rest),
        "fx-part-recover" => tools_fx::part_recover(eng, out, rest),
        "fx-registry-hive" => tools_fx::registry_hive(eng, out, rest),
        "fx-shadow-copy" => tools_fx::shadow_copy(eng, out, rest),
        "fx-swap-hiber" => tools_fx::swap_hiber(eng, out, rest),
        "fx-timeline" => tools_fx::timeline(eng, out, rest),
        "fx-usb-history" => tools_fx::usb_history(eng, out, rest),
        "fx-weblog-attack" => tools_fx::weblog_attack(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
