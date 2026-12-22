use crate::roster::TOOLS;
use crate::tools_ai;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "ai-agent-esc" => tools_ai::agent_esc(eng, out, rest),
        "ai-code-exec-review" => tools_ai::code_exec_review(eng, out, rest),
        "ai-dos-wallet" => tools_ai::dos_wallet(eng, out, rest),
        "ai-exfil-channel" => tools_ai::exfil_channel(eng, out, rest),
        "ai-finetune-poison" => tools_ai::finetune_poison(eng, out, rest),
        "ai-guardrail-bypass" => tools_ai::guardrail_bypass(eng, out, rest),
        "ai-guardrail-map" => tools_ai::guardrail_map(eng, out, rest),
        "ai-human-gate" => tools_ai::human_gate(eng, out, rest),
        "ai-indirect-inj" => tools_ai::indirect_inj(eng, out, rest),
        "ai-judge-replay" => tools_ai::judge_replay(eng, out, rest),
        "ai-mcp-audit" => tools_ai::mcp_audit(eng, out, rest),
        "ai-mcp-server-scan" => tools_ai::mcp_server_scan(eng, out, rest),
        "ai-memory-poison" => tools_ai::memory_poison(eng, out, rest),
        "ai-model-exfil-risk" => tools_ai::model_exfil_risk(eng, out, rest),
        "ai-multiagent-trust" => tools_ai::multiagent_trust(eng, out, rest),
        "ai-multimodal" => tools_ai::multimodal(eng, out, rest),
        "ai-output-handling" => tools_ai::output_handling(eng, out, rest),
        "ai-privacy-leak" => tools_ai::privacy_leak(eng, out, rest),
        "ai-promptinj" => tools_ai::promptinj(eng, out, rest),
        "ai-rag-exfil" => tools_ai::rag_exfil(eng, out, rest),
        "ai-rag-poison" => tools_ai::rag_poison(eng, out, rest),
        "ai-supply-model" => tools_ai::supply_model(eng, out, rest),
        "ai-sysleak" => tools_ai::sysleak(eng, out, rest),
        "ai-tool-abuse" => tools_ai::tool_abuse(eng, out, rest),
        "ai-vector-db-audit" => tools_ai::vector_db_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
