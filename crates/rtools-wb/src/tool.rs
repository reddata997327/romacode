use crate::roster::TOOLS;
use crate::tools_wb;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "wb-crawl" => tools_wb::crawl(eng, out, rest),
        "wb-render" => tools_wb::render(eng, out, rest),
        "wb-contentfuzz" => tools_wb::contentfuzz(eng, out, rest),
        "wb-parammine" => tools_wb::parammine(eng, out, rest),
        "wb-jsmine" => tools_wb::jsmine(eng, out, rest),
        "wb-apidisc" => tools_wb::apidisc(eng, out, rest),
        "wb-waybackdiff" => tools_wb::waybackdiff(eng, out, rest),
        "wb-robotsmine" => tools_wb::robotsmine(eng, out, rest),
        "wb-vhostfuzz" => tools_wb::vhostfuzz(eng, out, rest),
        "wb-sitemapgen" => tools_wb::sitemapgen(eng, out, rest),
        "wb-fuzz" => tools_wb::fuzz(eng, out, rest),
        "wb-fuzzbench" => tools_wb::fuzzbench(eng, out, rest),
        "wb-headerfuzz" => tools_wb::headerfuzz(eng, out, rest),
        "wb-methodfuzz" => tools_wb::methodfuzz(eng, out, rest),
        "wb-contenttypefuzz" => tools_wb::contenttypefuzz(eng, out, rest),
        "wb-cookiefuzz" => tools_wb::cookiefuzz(eng, out, rest),
        "wb-encodingfuzz" => tools_wb::encodingfuzz(eng, out, rest),
        "wb-rateprobe" => tools_wb::rateprobe(eng, out, rest),
        "wb-cachepoison" => tools_wb::cachepoison(eng, out, rest),
        "wb-uploadprobe" => tools_wb::uploadprobe(eng, out, rest),
        "wb-redirectfuzz" => tools_wb::redirectfuzz(eng, out, rest),
        "wb-corsprobe" => tools_wb::corsprobe(eng, out, rest),
        "wb-scan" => tools_wb::scan(eng, out, rest),
        "wb-nuclei" => tools_wb::nuclei(eng, out, rest),
        "wb-cmsvuln" => tools_wb::cmsvuln(eng, out, rest),
        "wb-knownfiles" => tools_wb::knownfiles(eng, out, rest),
        "wb-errorhunter" => tools_wb::errorhunter(eng, out, rest),
        "wb-takeover-web" => tools_wb::takeover_web(eng, out, rest),
        "wb-log4shell-class" => tools_wb::log4shell_class(eng, out, rest),
        "wb-apachedubbo-class" => tools_wb::apachedubbo_class(eng, out, rest),
        "wb-gitscan" => tools_wb::gitscan(eng, out, rest),
        "wb-sri-check" => tools_wb::sri_check(eng, out, rest),
        "wb-websocketdisc" => tools_wb::websocketdisc(eng, out, rest),
        "wb-healthcheck" => tools_wb::healthcheck(eng, out, rest),
        "wb-authmap" => tools_wb::authmap(eng, out, rest),
        "wb-bola-matrix" => tools_wb::bola_matrix(eng, out, rest),
        "wb-bfla-matrix" => tools_wb::bfla_matrix(eng, out, rest),
        "wb-sessiontest" => tools_wb::sessiontest(eng, out, rest),
        "wb-jwtaudit" => tools_wb::jwtaudit(eng, out, rest),
        "wb-oauthaudit" => tools_wb::oauthaudit(eng, out, rest),
        "wb-samlaudit" => tools_wb::samlaudit(eng, out, rest),
        "wb-mfaaudit" => tools_wb::mfaaudit(eng, out, rest),
        "wb-resetaudit" => tools_wb::resetaudit(eng, out, rest),
        "wb-massassign" => tools_wb::massassign(eng, out, rest),
        "wb-xss" => tools_wb::xss(eng, out, rest),
        "wb-sqli-web" => tools_wb::sqli_web(eng, out, rest),
        "wb-ssti" => tools_wb::ssti(eng, out, rest),
        "wb-xxe" => tools_wb::xxe(eng, out, rest),
        "wb-ssrf" => tools_wb::ssrf(eng, out, rest),
        "wb-cmdi" => tools_wb::cmdi(eng, out, rest),
        "wb-nosqli-web" => tools_wb::nosqli_web(eng, out, rest),
        "wb-ldaporm-inj" => tools_wb::ldaporm_inj(eng, out, rest),
        "wb-headerinj" => tools_wb::headerinj(eng, out, rest),
        "wb-protopollute" => tools_wb::protopollute(eng, out, rest),
        "wb-domxss-trace" => tools_wb::domxss_trace(eng, out, rest),
        "wb-postmessage" => tools_wb::postmessage(eng, out, rest),
        "wb-clickjack" => tools_wb::clickjack(eng, out, rest),
        "wb-csp-audit" => tools_wb::csp_audit(eng, out, rest),
        "wb-clientside-secrets" => tools_wb::clientside_secrets(eng, out, rest),
        "wb-wasm-audit" => tools_wb::wasm_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `wb list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
