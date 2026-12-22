use crate::roster::TOOLS;
use crate::tools_ma;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ma-behavior-report" => tools_ma::behavior_report(eng, out, rest),
        "ma-capa-class" => tools_ma::capa_class(eng, out, rest),
        "ma-config-extract" => tools_ma::config_extract(eng, out, rest),
        "ma-decompile-view" => tools_ma::decompile_view(eng, out, rest),
        "ma-deobfuscate" => tools_ma::deobfuscate(eng, out, rest),
        "ma-disasm" => tools_ma::disasm(eng, out, rest),
        "ma-doc-exploit-run" => tools_ma::doc_exploit_run(eng, out, rest),
        "ma-dotnet-analyze" => tools_ma::dotnet_analyze(eng, out, rest),
        "ma-hunt-fleet" => tools_ma::hunt_fleet(eng, out, rest),
        "ma-import-analyze" => tools_ma::import_analyze(eng, out, rest),
        "ma-ioc-extract" => tools_ma::ioc_extract(eng, out, rest),
        "ma-js-deob" => tools_ma::js_deob(eng, out, rest),
        "ma-mem-snap-diff" => tools_ma::mem_snap_diff(eng, out, rest),
        "ma-net-sim" => tools_ma::net_sim(eng, out, rest),
        "ma-persistence-observe" => tools_ma::persistence_observe(eng, out, rest),
        "ma-sandbox" => tools_ma::sandbox(eng, out, rest),
        "ma-script-analyze" => tools_ma::script_analyze(eng, out, rest),
        "ma-shellcode-analyze" => tools_ma::shellcode_analyze(eng, out, rest),
        "ma-similarity" => tools_ma::similarity(eng, out, rest),
        "ma-syscall-trace" => tools_ma::syscall_trace(eng, out, rest),
        "ma-triage" => tools_ma::triage(eng, out, rest),
        "ma-unpack" => tools_ma::unpack(eng, out, rest),
        "ma-vm-analyze" => tools_ma::vm_analyze(eng, out, rest),
        "ma-yara-gen" => tools_ma::yara_gen(eng, out, rest),
        "ma-yara-scan" => tools_ma::yara_scan(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
