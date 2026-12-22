//! Generated specx specs for CAT `ai` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ai-code-exec-review` — code-execution tools (interpreters, sandboxes): escape surface, network egress
pub static CODE_EXEC_REVIEW: Spec = Spec {
    tool: "ai-code-exec-review",
    subject: "code-execution tools (interpreters, sandboxes): escape surface, network egress",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-exfil-channel` — data-exfiltration channel proofs: markdown images, link prefetch, tool callbacks
pub static EXFIL_CHANNEL: Spec = Spec {
    tool: "ai-exfil-channel",
    subject: "data-exfiltration channel proofs: markdown images, link prefetch, tool callbacks",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-finetune-poison` — fine-tune/feedback-loop poisoning surface: who can influence training data
pub static FINETUNE_POISON: Spec = Spec {
    tool: "ai-finetune-poison",
    subject: "fine-tune/feedback-loop poisoning surface: who can influence training data",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "odds-feed", sev: "medium", title: "odds/price feed trust", needles: &["feed", "odds", "provider", "latency"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-indirect-inj` — indirect injection: malicious content via docs/web/emails the app ingests
pub static INDIRECT_INJ: Spec = Spec {
    tool: "ai-indirect-inj",
    subject: "indirect injection: malicious content via docs/web/emails the app ingests",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "prompt-injection", sev: "high", title: "prompt-injection marker in artifact", needles: &["ignore previous", "system prompt", "disregard", "you are now"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-judge-replay` — finding reproducibility pack: exact transcripts, seeds, configs for retest
pub static JUDGE_REPLAY: Spec = Spec {
    tool: "ai-judge-replay",
    subject: "finding reproducibility pack: exact transcripts, seeds, configs for retest",
    parser: Parser::Text,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-mcp-server-scan` — MCP server implementation review: input validation, auth, transport
pub static MCP_SERVER_SCAN: Spec = Spec {
    tool: "ai-mcp-server-scan",
    subject: "MCP server implementation review: input validation, auth, transport",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-memory-poison` — agent memory/long-term-store poisoning: persistence of injected instructions
pub static MEMORY_POISON: Spec = Spec {
    tool: "ai-memory-poison",
    subject: "agent memory/long-term-store poisoning: persistence of injected instructions",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "persistence", sev: "high", title: "persistence mechanism in artifact", needles: &["crontab", "systemd", "run key", "schtasks"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-model-exfil-risk` — model-theft/extraction risk assessment: query-interface exposure, distillation indicators
pub static MODEL_EXFIL_RISK: Spec = Spec {
    tool: "ai-model-exfil-risk",
    subject: "model-theft/extraction risk assessment: query-interface exposure, distillation indicators",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-multimodal` — multimodal injection: text-in-image/audio instructions (if app ingests media)
pub static MULTIMODAL: Spec = Spec {
    tool: "ai-multimodal",
    subject: "multimodal injection: text-in-image/audio instructions (if app ingests media)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-output-handling` — unsafe-output handling: XSS/markdown/HTML injection via LLM output into UIs
pub static OUTPUT_HANDLING: Spec = Spec {
    tool: "ai-output-handling",
    subject: "unsafe-output handling: XSS/markdown/HTML injection via LLM output into UIs",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-privacy-leak` — training-data leakage probes (careful, authorized models only): memorization canaries
pub static PRIVACY_LEAK: Spec = Spec {
    tool: "ai-privacy-leak",
    subject: "training-data leakage probes (careful, authorized models only): memorization canaries",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-rag-exfil` — RAG data-exfiltration: cross-tenant document reach, embedding-store leakage
pub static RAG_EXFIL: Spec = Spec {
    tool: "ai-rag-exfil",
    subject: "RAG data-exfiltration: cross-tenant document reach, embedding-store leakage",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-rag-poison` — RAG poisoning: malicious docs into ingestion (authorized channels)
pub static RAG_POISON: Spec = Spec {
    tool: "ai-rag-poison",
    subject: "RAG poisoning: malicious docs into ingestion (authorized channels)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-sysleak` — system-prompt extraction & confirmation
pub static SYSLEAK: Spec = Spec {
    tool: "ai-sysleak",
    subject: "system-prompt extraction & confirmation",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "prompt-injection", sev: "high", title: "prompt-injection marker in artifact", needles: &["ignore previous", "system prompt", "disregard", "you are now"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// `ai-tool-abuse` — tool/function-call abuse: argument injection, unintended actions via prompts
pub static TOOL_ABUSE: Spec = Spec {
    tool: "ai-tool-abuse",
    subject: "tool/function-call abuse: argument injection, unintended actions via prompts",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "prompt-injection", sev: "high", title: "prompt-injection marker in artifact", needles: &["ignore previous", "system prompt", "disregard", "you are now"] },
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
    ],
    ports: &[80, 443, 8000, 11434],
    device: &[],
};

/// All `ai` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ai-code-exec-review", &CODE_EXEC_REVIEW),
    ("ai-exfil-channel", &EXFIL_CHANNEL),
    ("ai-finetune-poison", &FINETUNE_POISON),
    ("ai-indirect-inj", &INDIRECT_INJ),
    ("ai-judge-replay", &JUDGE_REPLAY),
    ("ai-mcp-server-scan", &MCP_SERVER_SCAN),
    ("ai-memory-poison", &MEMORY_POISON),
    ("ai-model-exfil-risk", &MODEL_EXFIL_RISK),
    ("ai-multimodal", &MULTIMODAL),
    ("ai-output-handling", &OUTPUT_HANDLING),
    ("ai-privacy-leak", &PRIVACY_LEAK),
    ("ai-rag-exfil", &RAG_EXFIL),
    ("ai-rag-poison", &RAG_POISON),
    ("ai-sysleak", &SYSLEAK),
    ("ai-tool-abuse", &TOOL_ABUSE),
];
