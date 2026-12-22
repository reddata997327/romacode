use crate::roster::TOOLS;
use crate::tools_cx;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "cx-affiliate-fraud" => tools_cx::affiliate_fraud(eng, out, rest),
        "cx-balance-cache" => tools_cx::balance_cache(eng, out, rest),
        "cx-bonus-abuse" => tools_cx::bonus_abuse(eng, out, rest),
        "cx-bot-sim" => tools_cx::bot_sim(eng, out, rest),
        "cx-cashout-race" => tools_cx::cashout_race(eng, out, rest),
        "cx-client-tamper" => tools_cx::client_tamper(eng, out, rest),
        "cx-collusion-sim" => tools_cx::collusion_sim(eng, out, rest),
        "cx-crash-verify" => tools_cx::crash_verify(eng, out, rest),
        "cx-currency-round" => tools_cx::currency_round(eng, out, rest),
        "cx-exchange-match" => tools_cx::exchange_match(eng, out, rest),
        "cx-freespin-state" => tools_cx::freespin_state(eng, out, rest),
        "cx-gameconf-audit" => tools_cx::gameconf_audit(eng, out, rest),
        "cx-gli-matrix" => tools_cx::gli_matrix(eng, out, rest),
        "cx-inplay-latency" => tools_cx::inplay_latency(eng, out, rest),
        "cx-jackpot-audit" => tools_cx::jackpot_audit(eng, out, rest),
        "cx-kyc-bypass" => tools_cx::kyc_bypass(eng, out, rest),
        "cx-ledger-check" => tools_cx::ledger_check(eng, out, rest),
        "cx-live-rng-audit" => tools_cx::live_rng_audit(eng, out, rest),
        "cx-live-timing" => tools_cx::live_timing(eng, out, rest),
        "cx-multiaccount-detect" => tools_cx::multiaccount_detect(eng, out, rest),
        "cx-odds-feed" => tools_cx::odds_feed(eng, out, rest),
        "cx-outcome-corr" => tools_cx::outcome_corr(eng, out, rest),
        "cx-pf-verify" => tools_cx::pf_verify(eng, out, rest),
        "cx-promo-stack" => tools_cx::promo_stack(eng, out, rest),
        "cx-proto-fuzz" => tools_cx::proto_fuzz(eng, out, rest),
        "cx-proto-map" => tools_cx::proto_map(eng, out, rest),
        "cx-psp-callback" => tools_cx::psp_callback(eng, out, rest),
        "cx-race" => tools_cx::race(eng, out, rest),
        "cx-reel-analyze" => tools_cx::reel_analyze(eng, out, rest),
        "cx-refund-chargeback" => tools_cx::refund_chargeback(eng, out, rest),
        "cx-replay-test" => tools_cx::replay_test(eng, out, rest),
        "cx-rng-stats" => tools_cx::rng_stats(eng, out, rest),
        "cx-rtp-sim" => tools_cx::rtp_sim(eng, out, rest),
        "cx-seed-predict" => tools_cx::seed_predict(eng, out, rest),
        "cx-settle-audit" => tools_cx::settle_audit(eng, out, rest),
        "cx-shuffle-verify" => tools_cx::shuffle_verify(eng, out, rest),
        "cx-vendor-trust" => tools_cx::vendor_trust(eng, out, rest),
        "cx-wager-launder" => tools_cx::wager_launder(eng, out, rest),
        "cx-wallet-authz" => tools_cx::wallet_authz(eng, out, rest),
        "cx-withdraw-gate" => tools_cx::withdraw_gate(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
