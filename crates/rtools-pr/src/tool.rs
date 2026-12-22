use crate::roster::TOOLS;
use crate::tools_pr;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "pr-proxy" => tools_pr::proxy(eng, out, rest),
        "pr-h3proxy" => tools_pr::h3proxy(eng, out, rest),
        "pr-rewrite" => tools_pr::rewrite(eng, out, rest),
        "pr-interceptq" => tools_pr::interceptq(eng, out, rest),
        "pr-passive-audit" => tools_pr::passive_audit(eng, out, rest),
        "pr-trafficdump" => tools_pr::trafficdump(eng, out, rest),
        "pr-upstream-chain" => tools_pr::upstream_chain(eng, out, rest),
        "pr-certforge-admin" => tools_pr::certforge_admin(eng, out, rest),
        "pr-repeater" => tools_pr::repeater(eng, out, rest),
        "pr-intruder" => tools_pr::intruder(eng, out, rest),
        "pr-sequencer" => tools_pr::sequencer(eng, out, rest),
        "pr-turbo" => tools_pr::turbo(eng, out, rest),
        "pr-macroflow" => tools_pr::macroflow(eng, out, rest),
        "pr-diffproxy" => tools_pr::diffproxy(eng, out, rest),
        "pr-pcapmine" => tools_pr::pcapmine(eng, out, rest),
        "pr-tlsja-analyze" => tools_pr::tlsja_analyze(eng, out, rest),
        "pr-dnsmine" => tools_pr::dnsmine(eng, out, rest),
        "pr-netlog" => tools_pr::netlog(eng, out, rest),
        "pr-beaconhunt" => tools_pr::beaconhunt(eng, out, rest),
        "pr-streamcarve" => tools_pr::streamcarve(eng, out, rest),
        "pr-wsproxy" => tools_pr::wsproxy(eng, out, rest),
        "pr-wstap" => tools_pr::wstap(eng, out, rest),
        "pr-sockproxy" => tools_pr::sockproxy(eng, out, rest),
        "pr-grpctap" => tools_pr::grpctap(eng, out, rest),
        "pr-mqtap" => tools_pr::mqtap(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `pr list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
