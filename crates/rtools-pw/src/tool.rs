use crate::roster::TOOLS;
use crate::tools_pw;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "pw-archive-crack" => tools_pw::archive_crack(eng, out, rest),
        "pw-brute-db" => tools_pw::brute_db(eng, out, rest),
        "pw-brute-http" => tools_pw::brute_http(eng, out, rest),
        "pw-brute-proto" => tools_pw::brute_proto(eng, out, rest),
        "pw-combo-clean" => tools_pw::combo_clean(eng, out, rest),
        "pw-crack-fast" => tools_pw::crack_fast(eng, out, rest),
        "pw-crack-gpu" => tools_pw::crack_gpu(eng, out, rest),
        "pw-crack-slow" => tools_pw::crack_slow(eng, out, rest),
        "pw-credstuff-sim" => tools_pw::credstuff_sim(eng, out, rest),
        "pw-default-try" => tools_pw::default_try(eng, out, rest),
        "pw-hashid" => tools_pw::hashid(eng, out, rest),
        "pw-keystore-crack" => tools_pw::keystore_crack(eng, out, rest),
        "pw-krb-crack" => tools_pw::krb_crack(eng, out, rest),
        "pw-markov-train" => tools_pw::markov_train(eng, out, rest),
        "pw-mask-analyze" => tools_pw::mask_analyze(eng, out, rest),
        "pw-passphrase-gen" => tools_pw::passphrase_gen(eng, out, rest),
        "pw-rule-forge" => tools_pw::rule_forge(eng, out, rest),
        "pw-spray" => tools_pw::spray(eng, out, rest),
        "pw-wifi-crack" => tools_pw::wifi_crack(eng, out, rest),
        "pw-wordlist-forge" => tools_pw::wordlist_forge(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
