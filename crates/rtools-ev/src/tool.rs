use crate::roster::TOOLS;
use crate::tools_ev;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ev-alert-fidelity" => tools_ev::alert_fidelity(eng, out, rest),
        "ev-amsi-lab" => tools_ev::amsi_lab(eng, out, rest),
        "ev-av-check" => tools_ev::av_check(eng, out, rest),
        "ev-behavior-coverage" => tools_ev::behavior_coverage(eng, out, rest),
        "ev-detection-gap-map" => tools_ev::detection_gap_map(eng, out, rest),
        "ev-domain-rep" => tools_ev::domain_rep(eng, out, rest),
        "ev-edr-health" => tools_ev::edr_health(eng, out, rest),
        "ev-egress-map" => tools_ev::egress_map(eng, out, rest),
        "ev-entropy-analysis" => tools_ev::entropy_analysis(eng, out, rest),
        "ev-etw-audit" => tools_ev::etw_audit(eng, out, rest),
        "ev-jitter-profiles" => tools_ev::jitter_profiles(eng, out, rest),
        "ev-log-coverage" => tools_ev::log_coverage(eng, out, rest),
        "ev-macro-obfusc-lab" => tools_ev::macro_obfusc_lab(eng, out, rest),
        "ev-opsec-review" => tools_ev::opsec_review(eng, out, rest),
        "ev-packer-lab" => tools_ev::packer_lab(eng, out, rest),
        "ev-polyglot-lab" => tools_ev::polyglot_lab(eng, out, rest),
        "ev-purple-plan" => tools_ev::purple_plan(eng, out, rest),
        "ev-redirector-check" => tools_ev::redirector_check(eng, out, rest),
        "ev-sandbox-evasion-audit" => tools_ev::sandbox_evasion_audit(eng, out, rest),
        "ev-siem-latency" => tools_ev::siem_latency(eng, out, rest),
        "ev-sigma-runner" => tools_ev::sigma_runner(eng, out, rest),
        "ev-signature-coverage" => tools_ev::signature_coverage(eng, out, rest),
        "ev-string-obf" => tools_ev::string_obf(eng, out, rest),
        "ev-syscall-visibility" => tools_ev::syscall_visibility(eng, out, rest),
        "ev-traffic-parity" => tools_ev::traffic_parity(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
