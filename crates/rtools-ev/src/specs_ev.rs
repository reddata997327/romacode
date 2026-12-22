//! Generated specx specs for CAT `ev` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ev-alert-fidelity` — alert fidelity measurement: TP/FP rates on validated scenarios
pub static ALERT_FIDELITY: Spec = Spec {
    tool: "ev-alert-fidelity",
    subject: "alert fidelity measurement: TP/FP rates on validated scenarios",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "siem-pipeline", sev: "low", title: "SIEM pipeline data in artifact", needles: &["siem", "index", "alert", "latency"] },
        Check { key: "macho", sev: "low", title: "Mach-O/iOS binary in artifact", needles: &["mach-o", "cafebabe", "lc_"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-av-check` — AV/EDR coverage validation: controlled test files (EICAR-class + benign markers) across vectors
pub static AV_CHECK: Spec = Spec {
    tool: "ev-av-check",
    subject: "AV/EDR coverage validation: controlled test files (EICAR-class + benign markers) across vectors",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "av-posture", sev: "medium", title: "AV/EDR state in artifact", needles: &["defender", "quarantine", "signature", "enabled"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-behavior-coverage` — behavior-rule validation: execute MITRE-mapped benign behaviors, check rules fire
pub static BEHAVIOR_COVERAGE: Spec = Spec {
    tool: "ev-behavior-coverage",
    subject: "behavior-rule validation: execute MITRE-mapped benign behaviors, check rules fire",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-detection-gap-map` — MITRE ATT&CK coverage heatmap from all ev-* results
pub static DETECTION_GAP_MAP: Spec = Spec {
    tool: "ev-detection-gap-map",
    subject: "MITRE ATT&CK coverage heatmap from all ev-* results",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-edr-health` — sensor health/tamper-resistance audit: service status, self-defense, log gaps
pub static EDR_HEALTH: Spec = Spec {
    tool: "ev-edr-health",
    subject: "sensor health/tamper-resistance audit: service status, self-defense, log gaps",
    parser: Parser::Binary,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-entropy-analysis` — payload/binary entropy & structure analysis (both directions: spot packed malware, assess own lab artifacts)
pub static ENTROPY_ANALYSIS: Spec = Spec {
    tool: "ev-entropy-analysis",
    subject: "payload/binary entropy & structure analysis (both directions: spot packed malware, assess own lab artifacts)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-etw-audit` — ETW/logging provider coverage review (Windows, lab)
pub static ETW_AUDIT: Spec = Spec {
    tool: "ev-etw-audit",
    subject: "ETW/logging provider coverage review (Windows, lab)",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-log-coverage` — log-source coverage audit: are security events generated + shipped (Sysmon/eventd/auditd configs)
pub static LOG_COVERAGE: Spec = Spec {
    tool: "ev-log-coverage",
    subject: "log-source coverage audit: are security events generated + shipped (Sysmon/eventd/auditd configs)",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-packer-lab` — packer/crypter evaluation on benign binaries (lab): AV-trigger measurement
pub static PACKER_LAB: Spec = Spec {
    tool: "ev-packer-lab",
    subject: "packer/crypter evaluation on benign binaries (lab): AV-trigger measurement",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "av-posture", sev: "medium", title: "AV/EDR state in artifact", needles: &["defender", "quarantine", "signature", "enabled"] },
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-polyglot-lab` — file-format confusion samples (valid-in-two-formats) for scanner testing
pub static POLYGLOT_LAB: Spec = Spec {
    tool: "ev-polyglot-lab",
    subject: "file-format confusion samples (valid-in-two-formats) for scanner testing",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-sandbox-evasion-audit` — sandbox/analysis-evasion technique *detection* review (lab)
pub static SANDBOX_EVASION_AUDIT: Spec = Spec {
    tool: "ev-sandbox-evasion-audit",
    subject: "sandbox/analysis-evasion technique *detection* review (lab)",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-siem-latency` — SIEM pipeline latency/loss measurement: event→alert timing
pub static SIEM_LATENCY: Spec = Spec {
    tool: "ev-siem-latency",
    subject: "SIEM pipeline latency/loss measurement: event→alert timing",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "siem-pipeline", sev: "low", title: "SIEM pipeline data in artifact", needles: &["siem", "index", "alert", "latency"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-sigma-runner` — Sigma-rule validation: generate matching benign telemetry, verify rule fires
pub static SIGMA_RUNNER: Spec = Spec {
    tool: "ev-sigma-runner",
    subject: "Sigma-rule validation: generate matching benign telemetry, verify rule fires",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-signature-coverage` — detection-signature coverage: run known-bad hashes/patterns against stack (authorized)
pub static SIGNATURE_COVERAGE: Spec = Spec {
    tool: "ev-signature-coverage",
    subject: "detection-signature coverage: run known-bad hashes/patterns against stack (authorized)",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "sig-replay", sev: "high", title: "signature check missing nonce/chain binding", needles: &["ecrecover", "keccak256", "nonce"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "yara-match", sev: "high", title: "signature match in artifact", needles: &["rule ", "matched", "yara"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-string-obf` — ev-string-obf
pub static STRING_OBF: Spec = Spec {
    tool: "ev-string-obf",
    subject: "ev-string-obf",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-syscall-visibility` — telemetry visibility review: which syscalls/APIs the EDR sees (lab)
pub static SYSCALL_VISIBILITY: Spec = Spec {
    tool: "ev-syscall-visibility",
    subject: "telemetry visibility review: which syscalls/APIs the EDR sees (lab)",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "av-posture", sev: "medium", title: "AV/EDR state in artifact", needles: &["defender", "quarantine", "signature", "enabled"] },
        Check { key: "syscall-map", sev: "low", title: "syscall surface in artifact", needles: &["syscall", "int 0x80", "sysenter"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// `ev-traffic-parity` — does C2/test traffic match claimed cover traffic (self-assessment)
pub static TRAFFIC_PARITY: Spec = Spec {
    tool: "ev-traffic-parity",
    subject: "does C2/test traffic match claimed cover traffic (self-assessment)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[514, 1514, 9200, 5601],
    device: &[],
};

/// All `ev` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ev-alert-fidelity", &ALERT_FIDELITY),
    ("ev-av-check", &AV_CHECK),
    ("ev-behavior-coverage", &BEHAVIOR_COVERAGE),
    ("ev-detection-gap-map", &DETECTION_GAP_MAP),
    ("ev-edr-health", &EDR_HEALTH),
    ("ev-entropy-analysis", &ENTROPY_ANALYSIS),
    ("ev-etw-audit", &ETW_AUDIT),
    ("ev-log-coverage", &LOG_COVERAGE),
    ("ev-packer-lab", &PACKER_LAB),
    ("ev-polyglot-lab", &POLYGLOT_LAB),
    ("ev-sandbox-evasion-audit", &SANDBOX_EVASION_AUDIT),
    ("ev-siem-latency", &SIEM_LATENCY),
    ("ev-sigma-runner", &SIGMA_RUNNER),
    ("ev-signature-coverage", &SIGNATURE_COVERAGE),
    ("ev-string-obf", &STRING_OBF),
    ("ev-syscall-visibility", &SYSCALL_VISIBILITY),
    ("ev-traffic-parity", &TRAFFIC_PARITY),
];
