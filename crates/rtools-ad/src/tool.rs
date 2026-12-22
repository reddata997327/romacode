use crate::roster::TOOLS;
use crate::tools_ad;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ad-aclpath" => tools_ad::aclpath(eng, out, rest),
        "ad-asreproast" => tools_ad::asreproast(eng, out, rest),
        "ad-atexec" => tools_ad::atexec(eng, out, rest),
        "ad-azure-ad-bridge" => tools_ad::azure_bridge(eng, out, rest),
        "ad-bloodhound" => tools_ad::bloodhound(eng, out, rest),
        "ad-ca-audit" => tools_ad::ca_audit(eng, out, rest),
        "ad-cert-req" => tools_ad::cert_req(eng, out, rest),
        "ad-computermap" => tools_ad::computermap(eng, out, rest),
        "ad-credhunt-local" => tools_ad::credhunt_local(eng, out, rest),
        "ad-dcom-exec" => tools_ad::dcom_exec(eng, out, rest),
        "ad-dcsync-audit" => tools_ad::dcsync_audit(eng, out, rest),
        "ad-delegation-abuse" => tools_ad::delegation_abuse(eng, out, rest),
        "ad-dllhijack" => tools_ad::dllhijack(eng, out, rest),
        "ad-dnsenum" => tools_ad::dnsenum(eng, out, rest),
        "ad-esc-scan" => tools_ad::esc_scan(eng, out, rest),
        "ad-exchange-enum" => tools_ad::exchange_enum(eng, out, rest),
        "ad-exchange-spray" => tools_ad::exchange_spray(eng, out, rest),
        "ad-gpoaudit" => tools_ad::gpoaudit(eng, out, rest),
        "ad-groupmine" => tools_ad::groupmine(eng, out, rest),
        "ad-kerb-brute" => tools_ad::kerb_brute(eng, out, rest),
        "ad-kerb-policy" => tools_ad::kerb_policy(eng, out, rest),
        "ad-kerberoast" => tools_ad::kerberoast(eng, out, rest),
        "ad-kerbevent" => tools_ad::kerbevent(eng, out, rest),
        "ad-ldapenum" => tools_ad::ldapenum(eng, out, rest),
        "ad-mssql-lateral" => tools_ad::mssql_lateral(eng, out, rest),
        "ad-ntlmrelay-adcs" => tools_ad::ntlmrelay_adcs(eng, out, rest),
        "ad-oab-harvest" => tools_ad::oab_harvest(eng, out, rest),
        "ad-passthehash" => tools_ad::passthehash(eng, out, rest),
        "ad-patchgap" => tools_ad::patchgap(eng, out, rest),
        "ad-pkinit-audit" => tools_ad::pkinit_audit(eng, out, rest),
        "ad-preauth-scan" => tools_ad::preauth_scan(eng, out, rest),
        "ad-rdp-check" => tools_ad::rdp_check(eng, out, rest),
        "ad-registry-audit" => tools_ad::registry_audit(eng, out, rest),
        "ad-sccm-abuse-lab" => tools_ad::sccm_abuse_lab(eng, out, rest),
        "ad-sccm-enum" => tools_ad::sccm_enum(eng, out, rest),
        "ad-sharecrawl" => tools_ad::sharecrawl(eng, out, rest),
        "ad-smbenum" => tools_ad::smbenum(eng, out, rest),
        "ad-smbexec-class" => tools_ad::smbexec_class(eng, out, rest),
        "ad-smbrelay-audit" => tools_ad::smbrelay_audit(eng, out, rest),
        "ad-spnmap" => tools_ad::spnmap(eng, out, rest),
        "ad-svc-abuse" => tools_ad::svc_abuse(eng, out, rest),
        "ad-tgt-forge-audit" => tools_ad::tgt_forge_audit(eng, out, rest),
        "ad-ticketmgr" => tools_ad::ticketmgr(eng, out, rest),
        "ad-token-audit" => tools_ad::token_audit(eng, out, rest),
        "ad-trustmap" => tools_ad::trustmap(eng, out, rest),
        "ad-uac-audit" => tools_ad::uac_audit(eng, out, rest),
        "ad-userenum" => tools_ad::userenum(eng, out, rest),
        "ad-winprivesc" => tools_ad::winprivesc(eng, out, rest),
        "ad-winrm-exec" => tools_ad::winrm_exec(eng, out, rest),
        "ad-wmi-persist-audit" => tools_ad::wmi_persist_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
