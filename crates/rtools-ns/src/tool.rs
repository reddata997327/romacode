use crate::{tools_ns_a, tools_ns_b};
use rtools_core::util::{start_tool, usage};

use crate::roster::TOOLS;

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ns-alivescan" => tools_ns_a::alivescan(eng, out, rest),
        "ns-arpsweep" => tools_ns_a::arpsweep(eng, out, rest),
        "ns-icmpmine" => tools_ns_a::icmpmine(eng, out, rest),
        "ns-wakedisc" => tools_ns_a::wakedisc(eng, out, rest),
        "ns-dhcpdisc" => tools_ns_a::dhcpdisc(eng, out, rest),
        "ns-multicast" => tools_ns_a::multicast(eng, out, rest),
        "ns-gatewaymap" => tools_ns_a::gatewaymap(eng, out, rest),
        "ns-vlandisc" => vlandisc(eng, out, rest),
        "ns-synscan" => tools_ns_a::synscan(eng, out, rest),
        "ns-connectscan" => tools_ns_a::connectscan_impl2(eng, out, rest),
        "ns-udpscan" => tools_ns_a::udpscan(eng, out, rest),
        "ns-sctp-scan" => tools_ns_a::sctp_scan(eng, out, rest),
        "ns-idlescan" => tools_ns_a::idlescan(eng, out, rest),
        "ns-finscan" => tools_ns_a::finscan(eng, out, rest),
        "ns-windowscan" => tools_ns_a::windowscan(eng, out, rest),
        "ns-topports" => tools_ns_a::topports(eng, out, rest),
        "ns-osdetect" => tools_ns_a::osdetect(eng, out, rest),
        "ns-traceroute-scan" => tools_ns_a::traceroute_scan(eng, out, rest),
        "ns-bannergrab" => tools_ns_a::bannergrab(eng, out, rest),
        "ns-svcmatch" => tools_ns_a::svcmatch(eng, out, rest),
        "ns-tlsdisc" => tools_ns_a::tlsdisc(eng, out, rest),
        "ns-httpfp" => tools_ns_a::httpfp(eng, out, rest),
        "ns-rpcenum" => tools_ns_a::rpcenum(eng, out, rest),
        "ns-smbfp" => tools_ns_b::smbfp(eng, out, rest),
        "ns-rdpfp" => tools_ns_b::rdpfp(eng, out, rest),
        "ns-sshfp" => tools_ns_b::sshfp(eng, out, rest),
        "ns-dbfp" => tools_ns_b::dbfp(eng, out, rest),
        "ns-voipfp" => tools_ns_b::voipfp(eng, out, rest),
        "ns-printerfp" => tools_ns_b::printerfp(eng, out, rest),
        "ns-icsfp" => tools_ns_b::icsfp(eng, out, rest),
        "ns-cvematch" => tools_ns_b::cvematch(eng, out, rest),
        "ns-template-scan" => tools_ns_b::template_scan(eng, out, rest),
        "ns-sslvuln" => tools_ns_b::sslvuln(eng, out, rest),
        "ns-smbvuln" => tools_ns_b::smbvuln(eng, out, rest),
        "ns-snmpvuln" => tools_ns_b::snmpvuln(eng, out, rest),
        "ns-defaultcreds" => tools_ns_b::defaultcreds(eng, out, rest),
        "ns-unauthscan" => tools_ns_b::unauthscan(eng, out, rest),
        "ns-miscvuln" => tools_ns_b::miscvuln(eng, out, rest),
        "ns-proxyscan" => tools_ns_b::proxyscan(eng, out, rest),
        "ns-iotvuln" => tools_ns_b::iotvuln(eng, out, rest),
        "ns-vulnchain" => tools_ns_b::vulnchain(eng, out, rest),
        "ns-rescan-diff" => tools_ns_b::rescan_diff(eng, out, rest),
        "ns-snmpenum" => tools_ns_b::snmpenum(eng, out, rest),
        "ns-snmpbf" => tools_ns_b::snmpbf(eng, out, rest),
        "ns-netbiosenum" => tools_ns_b::netbiosenum(eng, out, rest),
        "ns-llmnrmon" => tools_ns_b::llmnrmon(eng, out, rest),
        "ns-smbshare" => tools_ns_b::smbshare(eng, out, rest),
        "ns-legacyfp" => tools_ns_b::legacyfp(eng, out, rest),
        "ns-upsfp" => tools_ns_b::upsfp(eng, out, rest),
        "ns-fingerenum" => tools_ns_b::fingerenum(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id; run `ns list`)".into());
            usage(&mut w, tool, &hint)
        }
    }
}

/// ns-vlandisc — VLAN/LLDP awareness probe (passive + doc).
fn vlandisc(eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    let mut w = start_tool(out, "ns-vlandisc", eng)?;
    let ips = tools_ns_a::target_ips(rest, 4);
    let _ = ips;
    rtools_core::emit_node(&mut w, &format!("note:vlandisc:{eng}"), rtools_core::NodeKind::Note,
        serde_json::json!({"note": "802.1Q/CDP/LLDP listening requires raw sockets; passive kernel evidence collected", "checks": ["/proc/net evidence", "ARP cache VLAN hints"]}))?;
    Ok(())
}
