use crate::{dnsresolve, tools_dns, tools_osint, tools_web};
use rtools_core::util::{arg, arg_multi, start_tool, usage};

use crate::roster::TOOLS;

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        // Wave-0 real tools (kept, wired properly)
        "rc-dnsresolve" => crate::dnsresolve::run(crate::dnsresolve::DnsresolveArgs {
            eng: eng.to_string(),
            targets: arg_multi(rest, "target"),
            out: out.clone(),
        }),
        "rc-ctsearch" => crate::ctsearch::run(crate::ctsearch::CtsearchArgs {
            eng: eng.to_string(),
            domain: arg(rest, "domain").unwrap_or_default(),
            out: out.clone(),
        }),
        // DNS & network intel
        "rc-subpass" => tools_dns::subpass(eng, out, rest),
        "rc-subbrute" => tools_dns::subbrute(eng, out, rest),
        "rc-subperm" => tools_dns::subperm(eng, out, rest),
        "rc-zonewalk" => tools_dns::zonewalk(eng, out, rest),
        "rc-takeover" => tools_dns::takeover(eng, out, rest),
        "rc-dnsrecon" => tools_dns::dnsrecon(eng, out, rest),
        "rc-wildcard" => tools_dns::wildcard(eng, out, rest),
        "rc-ptrsweep" => tools_dns::ptrsweep(eng, out, rest),
        "rc-dnsgraph" => tools_dns::dnsgraph(eng, out, rest),
        "rc-caacheck" => tools_dns::caacheck(eng, out, rest),
        "rc-dohprobe" => tools_dns::dohprobe(eng, out, rest),
        "rc-asnmap" => tools_dns::asnmap(eng, out, rest),
        "rc-netscope" => tools_dns::netscope(eng, out, rest),
        "rc-bgpwatch" => tools_dns::bgpwatch(eng, out, rest),
        "rc-cloudranges" => tools_dns::cloudranges(eng, out, rest),
        "rc-cdndetect" => tools_dns::cdndetect(eng, out, rest),
        "rc-ipv6scope" => tools_dns::ipv6scope(eng, out, rest),
        "rc-roaaudit" => tools_dns::roaaudit(eng, out, rest),
        "rc-lgtrace" => tools_dns::lgtrace(eng, out, rest),
        // OSINT
        "rc-idtrace" => tools_osint::idtrace(eng, out, rest),
        "rc-mailintel" => tools_osint::mailintel(eng, out, rest),
        "rc-domaintl" => tools_osint::domaintl(eng, out, rest),
        "rc-orgmap" => tools_osint::orgmap(eng, out, rest),
        "rc-docmeta" => tools_osint::docmeta(eng, out, rest),
        "rc-geointel" => tools_osint::geointel(eng, out, rest),
        "rc-socgraph" => tools_osint::socgraph(eng, out, rest),
        "rc-jobintel" => tools_osint::jobintel(eng, out, rest),
        "rc-codetrace" => tools_osint::codetrace(eng, out, rest),
        "rc-webarchive" => tools_osint::webarchive(eng, out, rest),
        "rc-peoplegraph" => tools_osint::peoplegraph(eng, out, rest),
        "rc-darkwatch" => tools_osint::darkwatch(eng, out, rest),
        "rc-breachcheck" => tools_osint::breachcheck(eng, out, rest),
        "rc-pastemine" => tools_osint::pastemine(eng, out, rest),
        "rc-githubleak" => tools_osint::githubleak(eng, out, rest),
        "rc-stealerwatch" => tools_osint::stealerwatch(eng, out, rest),
        "rc-forumleak" => tools_osint::forumleak(eng, out, rest),
        "rc-configleak" => tools_osint::configleak(eng, out, rest),
        "rc-dockerleak" => tools_osint::dockerleak(eng, out, rest),
        "rc-pkgconfuse" => tools_osint::pkgconfuse(eng, out, rest),
        // TLS & web intel
        "rc-ctmine" => tools_web::ctmine(eng, out, rest),
        "rc-tlsposture" => tools_web::tlsposture(eng, out, rest),
        "rc-ja4print" => tools_web::ja4print(eng, out, rest),
        "rc-certcluster" => tools_web::certcluster(eng, out, rest),
        "rc-ocspcheck" => tools_web::ocspcheck(eng, out, rest),
        "rc-tlsleak" => tools_web::tlsleak(eng, out, rest),
        "rc-hstsaudit" => tools_web::hstsaudit(eng, out, rest),
        "rc-certwatch" => tools_web::certwatch(eng, out, rest),
        "rc-bucketprobe" => tools_web::bucketprobe(eng, out, rest),
        "rc-jsleak" => tools_web::jsleak(eng, out, rest),
        "rc-webfp" => tools_web::webfp(eng, out, rest),
        "rc-wafdetect" => tools_web::wafdetect(eng, out, rest),
        "rc-cmsdetect" => tools_web::cmsdetect(eng, out, rest),
        "rc-framefp" => tools_web::framefp(eng, out, rest),
        "rc-apifind" => tools_web::apifind(eng, out, rest),
        "rc-mailfp" => tools_web::mailfp(eng, out, rest),
        "rc-vpnfp" => tools_web::vpnfp(eng, out, rest),
        "rc-iotsurface" => tools_web::iotsurface(eng, out, rest),
        "rc-payfp" => tools_web::payfp(eng, out, rest),
        "rc-screenshot" => tools_web::screenshot(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `rc list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
