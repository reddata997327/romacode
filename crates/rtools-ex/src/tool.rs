use crate::roster::TOOLS;
use crate::tools_ex;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ex-aslr-brute" => tools_ex::aslr_brute(eng, out, rest),
        "ex-badchar-finder" => tools_ex::badchar_finder(eng, out, rest),
        "ex-browser-fuzz" => tools_ex::browser_fuzz(eng, out, rest),
        "ex-corpus-min" => tools_ex::corpus_min(eng, out, rest),
        "ex-crash-reduce" => tools_ex::crash_reduce(eng, out, rest),
        "ex-crash-triage" => tools_ex::crash_triage(eng, out, rest),
        "ex-cred-payload-lab" => tools_ex::cred_payload_lab(eng, out, rest),
        "ex-debug-engine" => tools_ex::debug_engine(eng, out, rest),
        "ex-deser-dotnet" => tools_ex::deser_dotnet(eng, out, rest),
        "ex-deser-java" => tools_ex::deser_java(eng, out, rest),
        "ex-deser-php" => tools_ex::deser_php(eng, out, rest),
        "ex-deser-python" => tools_ex::deser_python(eng, out, rest),
        "ex-deser-ruby-node" => tools_ex::deser_ruby_node(eng, out, rest),
        "ex-dll-side-load-lab" => tools_ex::dll_side_load_lab(eng, out, rest),
        "ex-fmtstr-kit" => tools_ex::fmtstr_kit(eng, out, rest),
        "ex-fuzz-api" => tools_ex::fuzz_api(eng, out, rest),
        "ex-fuzz-cmp" => tools_ex::fuzz_cmp(eng, out, rest),
        "ex-fuzz-core" => tools_ex::fuzz_core(eng, out, rest),
        "ex-fuzz-farm" => tools_ex::fuzz_farm(eng, out, rest),
        "ex-fuzz-file" => tools_ex::fuzz_file(eng, out, rest),
        "ex-fuzz-harness" => tools_ex::fuzz_harness(eng, out, rest),
        "ex-fuzz-net" => tools_ex::fuzz_net(eng, out, rest),
        "ex-heap-model" => tools_ex::heap_model(eng, out, rest),
        "ex-hta-lnk-lab" => tools_ex::hta_lnk_lab(eng, out, rest),
        "ex-macro-lab" => tools_ex::macro_lab(eng, out, rest),
        "ex-mitigation-scan" => tools_ex::mitigation_scan(eng, out, rest),
        "ex-nday-browser" => tools_ex::nday_browser(eng, out, rest),
        "ex-pattern" => tools_ex::pattern(eng, out, rest),
        "ex-payload-obey" => tools_ex::payload_obey(eng, out, rest),
        "ex-payloadgen" => tools_ex::payloadgen(eng, out, rest),
        "ex-polyglot-file" => tools_ex::polyglot_file(eng, out, rest),
        "ex-pwn-template" => tools_ex::pwn_template(eng, out, rest),
        "ex-rop-gadget" => tools_ex::rop_gadget(eng, out, rest),
        "ex-sandbox-escape-lab" => tools_ex::sandbox_escape_lab(eng, out, rest),
        "ex-sanitize-run" => tools_ex::sanitize_run(eng, out, rest),
        "ex-shellcode-enc" => tools_ex::shellcode_enc(eng, out, rest),
        "ex-stager-http" => tools_ex::stager_http(eng, out, rest),
        "ex-syscall-map" => tools_ex::syscall_map(eng, out, rest),
        "ex-wasm-fuzz" => tools_ex::wasm_fuzz(eng, out, rest),
        "ex-xss-to-rce-lab" => tools_ex::xss_to_rce_lab(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
