use crate::roster::TOOLS;
use crate::tools_se;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "se-awareness-content" => tools_se::awareness_content(eng, out, rest),
        "se-badge-audit" => tools_se::badge_audit(eng, out, rest),
        "se-breach-persona-check" => tools_se::breach_persona_check(eng, out, rest),
        "se-camera-coverage" => tools_se::camera_coverage(eng, out, rest),
        "se-campaign" => tools_se::campaign(eng, out, rest),
        "se-drop-usb-lab" => tools_se::drop_usb_lab(eng, out, rest),
        "se-exec-exposure" => tools_se::exec_exposure(eng, out, rest),
        "se-landing-lab" => tools_se::landing_lab(eng, out, rest),
        "se-lock-audit" => tools_se::lock_audit(eng, out, rest),
        "se-mail-forge" => tools_se::mail_forge(eng, out, rest),
        "se-org-culture-intel" => tools_se::org_culture_intel(eng, out, rest),
        "se-physical-survey" => tools_se::physical_survey(eng, out, rest),
        "se-pretext-doc" => tools_se::pretext_doc(eng, out, rest),
        "se-qr-campaign" => tools_se::qr_campaign(eng, out, rest),
        "se-report-metrics" => tools_se::report_metrics(eng, out, rest),
        "se-smishing-sim" => tools_se::smishing_sim(eng, out, rest),
        "se-tailgate-test" => tools_se::tailgate_test(eng, out, rest),
        "se-target-profile" => tools_se::target_profile(eng, out, rest),
        "se-vishing-script" => tools_se::vishing_script(eng, out, rest),
        "se-visitor-proc-audit" => tools_se::visitor_proc_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
