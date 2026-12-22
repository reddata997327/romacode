use crate::roster::TOOLS;
use crate::tools_pe;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "pe-browser-creds" => tools_pe::browser_creds(eng, out, rest),
        "pe-bulk-transfer-bench" => tools_pe::bulk_transfer_bench(eng, out, rest),
        "pe-c2-core" => tools_pe::c2_core(eng, out, rest),
        "pe-c2-dns" => tools_pe::c2_dns(eng, out, rest),
        "pe-c2-doh" => tools_pe::c2_doh(eng, out, rest),
        "pe-c2-https" => tools_pe::c2_https(eng, out, rest),
        "pe-c2-icmp" => tools_pe::c2_icmp(eng, out, rest),
        "pe-c2-p2p" => tools_pe::c2_p2p(eng, out, rest),
        "pe-c2-websocket" => tools_pe::c2_websocket(eng, out, rest),
        "pe-container-breakout-audit" => tools_pe::container_breakout_audit(eng, out, rest),
        "pe-cred-harvest-linux" => tools_pe::cred_harvest_linux(eng, out, rest),
        "pe-cred-harvest-win" => tools_pe::cred_harvest_win(eng, out, rest),
        "pe-cred-vault" => tools_pe::cred_vault(eng, out, rest),
        "pe-cron-audit" => tools_pe::cron_audit(eng, out, rest),
        "pe-dlp-test" => tools_pe::dlp_test(eng, out, rest),
        "pe-dns-tunnel" => tools_pe::dns_tunnel(eng, out, rest),
        "pe-exfil-cloud-sim" => tools_pe::exfil_cloud_sim(eng, out, rest),
        "pe-exfil-dns-sim" => tools_pe::exfil_dns_sim(eng, out, rest),
        "pe-exfil-mail-sim" => tools_pe::exfil_mail_sim(eng, out, rest),
        "pe-exfil-sim" => tools_pe::exfil_sim(eng, out, rest),
        "pe-history-mining" => tools_pe::history_mining(eng, out, rest),
        "pe-http-tunnel" => tools_pe::http_tunnel(eng, out, rest),
        "pe-icmp-tunnel" => tools_pe::icmp_tunnel(eng, out, rest),
        "pe-implant-forge" => tools_pe::implant_forge(eng, out, rest),
        "pe-kernel-exploit-map" => tools_pe::kernel_exploit_map(eng, out, rest),
        "pe-keychain-dump" => tools_pe::keychain_dump(eng, out, rest),
        "pe-linprivesc" => tools_pe::linprivesc(eng, out, rest),
        "pe-lsass-scope" => tools_pe::lsass_scope(eng, out, rest),
        "pe-nfs-audit" => tools_pe::nfs_audit(eng, out, rest),
        "pe-pivot-map" => tools_pe::pivot_map(eng, out, rest),
        "pe-polkit-audit" => tools_pe::polkit_audit(eng, out, rest),
        "pe-port-forward" => tools_pe::port_forward(eng, out, rest),
        "pe-route-inject-lab" => tools_pe::route_inject_lab(eng, out, rest),
        "pe-socks-pivot" => tools_pe::socks_pivot(eng, out, rest),
        "pe-ssh-agent-abuse" => tools_pe::ssh_agent_abuse(eng, out, rest),
        "pe-sudo-audit" => tools_pe::sudo_audit(eng, out, rest),
        "pe-suid-audit" => tools_pe::suid_audit(eng, out, rest),
        "pe-token-harvest" => tools_pe::token_harvest(eng, out, rest),
        "pe-vlan-hop-lab" => tools_pe::vlan_hop_lab(eng, out, rest),
        "pe-wifi-cred-harvest" => tools_pe::wifi_cred_harvest(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
