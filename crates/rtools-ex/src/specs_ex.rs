//! Generated specx specs for CAT `ex` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ex-aslr-brute` — ASLR analysis: entropy measurement, brute-force feasibility (32-bit/forkers)
pub static ASLR_BRUTE: Spec = Spec {
    tool: "ex-aslr-brute",
    subject: "ASLR analysis: entropy measurement, brute-force feasibility (32-bit/forkers)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-browser-fuzz` — browser/renderer fuzzing harness (lab builds): DOM/JS-engine inputs
pub static BROWSER_FUZZ: Spec = Spec {
    tool: "ex-browser-fuzz",
    subject: "browser/renderer fuzzing harness (lab builds): DOM/JS-engine inputs",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-corpus-min` — corpus minimization + dedup engine
pub static CORPUS_MIN: Spec = Spec {
    tool: "ex-corpus-min",
    subject: "corpus minimization + dedup engine",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-crash-reduce` — testcase reducer for crashing inputs
pub static CRASH_REDUCE: Spec = Spec {
    tool: "ex-crash-reduce",
    subject: "testcase reducer for crashing inputs",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-crash-triage` — crash analysis: fault classification, exploitability estimate
pub static CRASH_TRIAGE: Spec = Spec {
    tool: "ex-crash-triage",
    subject: "crash analysis: fault classification, exploitability estimate",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-cred-payload-lab` — credential-harvest simulation payloads (fake auth prompts in lab)
pub static CRED_PAYLOAD_LAB: Spec = Spec {
    tool: "ex-cred-payload-lab",
    subject: "credential-harvest simulation payloads (fake auth prompts in lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "prompt-injection", sev: "high", title: "prompt-injection marker in artifact", needles: &["ignore previous", "system prompt", "disregard", "you are now"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-debug-engine` — Rust debugger core: breakpoints, memory maps, registers, scripting
pub static DEBUG_ENGINE: Spec = Spec {
    tool: "ex-debug-engine",
    subject: "Rust debugger core: breakpoints, memory maps, registers, scripting",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-dll-side-load-lab` — DLL side-loading PoC generator (detection testing, lab)
pub static DLL_SIDE_LOAD_LAB: Spec = Spec {
    tool: "ex-dll-side-load-lab",
    subject: "DLL side-loading PoC generator (detection testing, lab)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-fuzz-api` — API fuzzing at coverage level for local services (not just HTTP)
pub static FUZZ_API: Spec = Spec {
    tool: "ex-fuzz-api",
    subject: "API fuzzing at coverage level for local services (not just HTTP)",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-fuzz-cmp` — comparative/differential fuzzing: two implementations, same input
pub static FUZZ_CMP: Spec = Spec {
    tool: "ex-fuzz-cmp",
    subject: "comparative/differential fuzzing: two implementations, same input",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-fuzz-net` — network-protocol fuzzer: stateful server fuzzing (lab)
pub static FUZZ_NET: Spec = Spec {
    tool: "ex-fuzz-net",
    subject: "network-protocol fuzzer: stateful server fuzzing (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-heap-model` — heap-grooming assistant: allocator behavior modeling (ptmalloc/glibc focus)
pub static HEAP_MODEL: Spec = Spec {
    tool: "ex-heap-model",
    subject: "heap-grooming assistant: allocator behavior modeling (ptmalloc/glibc focus)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "heap-state", sev: "medium", title: "heap allocator state in artifact", needles: &["malloc", "heap", "chunk", "free("] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-mitigation-scan` — binary mitigation matrix: NX/ASLR/PIE/Canary/CFI/RELRO/Fortify
pub static MITIGATION_SCAN: Spec = Spec {
    tool: "ex-mitigation-scan",
    subject: "binary mitigation matrix: NX/ASLR/PIE/Canary/CFI/RELRO/Fortify",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-nday-browser` — browser n-day reproduction kit: public-PoC validation in lab
pub static NDAY_BROWSER: Spec = Spec {
    tool: "ex-nday-browser",
    subject: "browser n-day reproduction kit: public-PoC validation in lab",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-pattern` — cyclic pattern generation/offset finding (De Bruijn)
pub static PATTERN: Spec = Spec {
    tool: "ex-pattern",
    subject: "cyclic pattern generation/offset finding (De Bruijn)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-rop-gadget` — ROP/JOP/COP gadget discovery + chain building
pub static ROP_GADGET: Spec = Spec {
    tool: "ex-rop-gadget",
    subject: "ROP/JOP/COP gadget discovery + chain building",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-sandbox-escape-lab` — renderer sandbox-escape feasibility review (research-lab)
pub static SANDBOX_ESCAPE_LAB: Spec = Spec {
    tool: "ex-sandbox-escape-lab",
    subject: "renderer sandbox-escape feasibility review (research-lab)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-sanitize-run` — sanitizer-instrumented runner: ASAN/MSAN/UBSAN builds in lab
pub static SANITIZE_RUN: Spec = Spec {
    tool: "ex-sanitize-run",
    subject: "sanitizer-instrumented runner: ASAN/MSAN/UBSAN builds in lab",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "sanitizer", sev: "medium", title: "sanitizer report in artifact", needles: &["asan", "ubsan", "heap-buffer-overflow", "addresssanitizer"] },
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-syscall-map` — syscall/seccomp surface mapping for shells/stagers
pub static SYSCALL_MAP: Spec = Spec {
    tool: "ex-syscall-map",
    subject: "syscall/seccomp surface mapping for shells/stagers",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "syscall-map", sev: "low", title: "syscall surface in artifact", needles: &["syscall", "int 0x80", "sysenter"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-wasm-fuzz` — WASM module fuzzing: parsers/validators
pub static WASM_FUZZ: Spec = Spec {
    tool: "ex-wasm-fuzz",
    subject: "WASM module fuzzing: parsers/validators",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "wasm-module", sev: "low", title: "wasm module in artifact", needles: &["\\0asm", "wasm", "export"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// `ex-xss-to-rce-lab` — client-to-host escalation chains (XSS→Electron IPC→RCE) in lab
pub static XSS_TO_RCE_LAB: Spec = Spec {
    tool: "ex-xss-to-rce-lab",
    subject: "client-to-host escalation chains (XSS→Electron IPC→RCE) in lab",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "webview-risk", sev: "high", title: "webview / deep-link exposure", needles: &["addjavascriptinterface", "loadurl", "urlscheme", "intent"] },
    ],
    ports: &[80, 443],
    device: &["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
};

/// All `ex` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ex-aslr-brute", &ASLR_BRUTE),
    ("ex-browser-fuzz", &BROWSER_FUZZ),
    ("ex-corpus-min", &CORPUS_MIN),
    ("ex-crash-reduce", &CRASH_REDUCE),
    ("ex-crash-triage", &CRASH_TRIAGE),
    ("ex-cred-payload-lab", &CRED_PAYLOAD_LAB),
    ("ex-debug-engine", &DEBUG_ENGINE),
    ("ex-dll-side-load-lab", &DLL_SIDE_LOAD_LAB),
    ("ex-fuzz-api", &FUZZ_API),
    ("ex-fuzz-cmp", &FUZZ_CMP),
    ("ex-fuzz-net", &FUZZ_NET),
    ("ex-heap-model", &HEAP_MODEL),
    ("ex-mitigation-scan", &MITIGATION_SCAN),
    ("ex-nday-browser", &NDAY_BROWSER),
    ("ex-pattern", &PATTERN),
    ("ex-rop-gadget", &ROP_GADGET),
    ("ex-sandbox-escape-lab", &SANDBOX_ESCAPE_LAB),
    ("ex-sanitize-run", &SANITIZE_RUN),
    ("ex-syscall-map", &SYSCALL_MAP),
    ("ex-wasm-fuzz", &WASM_FUZZ),
    ("ex-xss-to-rce-lab", &XSS_TO_RCE_LAB),
];
