use crate::roster::TOOLS;
use crate::tools_bc;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "bc-access-control" => tools_bc::access_control(eng, out, rest),
        "bc-account-abstraction" => tools_bc::account_abstraction(eng, out, rest),
        "bc-addrvalidate" => tools_bc::addrvalidate(eng, out, rest),
        "bc-approval-audit" => tools_bc::approval_audit(eng, out, rest),
        "bc-bridge-logic" => tools_bc::bridge_logic(eng, out, rest),
        "bc-chain-reorg" => tools_bc::chain_reorg(eng, out, rest),
        "bc-fuzz-contract" => tools_bc::fuzz_contract(eng, out, rest),
        "bc-gas-grief" => tools_bc::gas_grief(eng, out, rest),
        "bc-hash-audit" => tools_bc::hash_audit(eng, out, rest),
        "bc-hw-wallet-int" => tools_bc::hw_wallet_int(eng, out, rest),
        "bc-jwt-crypto" => tools_bc::jwt_crypto(eng, out, rest),
        "bc-mev-surface" => tools_bc::mev_surface(eng, out, rest),
        "bc-multisig-audit" => tools_bc::multisig_audit(eng, out, rest),
        "bc-node-rpc-audit" => tools_bc::node_rpc_audit(eng, out, rest),
        "bc-oracle-manip" => tools_bc::oracle_manip(eng, out, rest),
        "bc-proxy-audit" => tools_bc::proxy_audit(eng, out, rest),
        "bc-random-audit" => tools_bc::random_audit(eng, out, rest),
        "bc-reentrancy-check" => tools_bc::reentrancy_check(eng, out, rest),
        "bc-seed-audit" => tools_bc::seed_audit(eng, out, rest),
        "bc-sig-replay" => tools_bc::sig_replay(eng, out, rest),
        "bc-static-scan" => tools_bc::static_scan(eng, out, rest),
        "bc-tls-deep" => tools_bc::tls_deep(eng, out, rest),
        "bc-token-logic" => tools_bc::token_logic(eng, out, rest),
        "bc-tx-sim" => tools_bc::tx_sim(eng, out, rest),
        "bc-vrf-audit" => tools_bc::vrf_audit(eng, out, rest),
        "bc-wallet-connect" => tools_bc::wallet_connect(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
