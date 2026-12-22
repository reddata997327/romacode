//! Generated specx specs for CAT `ma` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ma-behavior-report` — behavior→ATT&CK mapping report
pub static BEHAVIOR_REPORT: Spec = Spec {
    tool: "ma-behavior-report",
    subject: "behavior→ATT&CK mapping report",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
        Check { key: "osint-persona", sev: "medium", title: "OSINT persona material in artifact", needles: &["email", "linkedin", "breach", "password"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-capa-class` — capability identification: what the binary can do (MITRE-mapped)
pub static CAPA_CLASS: Spec = Spec {
    tool: "ma-capa-class",
    subject: "capability identification: what the binary can do (MITRE-mapped)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-config-extract` — malware config extraction: C2 addresses, keys, campaign IDs (known families)
pub static CONFIG_EXTRACT: Spec = Spec {
    tool: "ma-config-extract",
    subject: "malware config extraction: C2 addresses, keys, campaign IDs (known families)",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-decompile-view` — pseudo-code lifting for key functions
pub static DECOMPILE_VIEW: Spec = Spec {
    tool: "ma-decompile-view",
    subject: "pseudo-code lifting for key functions",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-deobfuscate` — generic deobfuscation: string decryption emulation, control-flow cleanup
pub static DEOBFUSCATE: Spec = Spec {
    tool: "ma-deobfuscate",
    subject: "generic deobfuscation: string decryption emulation, control-flow cleanup",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "anti-forensics", sev: "medium", title: "anti-forensic / log-tampering indicator", needles: &["deleted", "zeroed", "vssadmin", "cleared"] },
        Check { key: "deobfuscation", sev: "medium", title: "obfuscation artifact", needles: &["eval(", "fromcharcode", "base64", "xor"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-disasm` — disassembly engine: x86/x64/ARM64 with analysis
pub static DISASM: Spec = Spec {
    tool: "ma-disasm",
    subject: "disassembly engine: x86/x64/ARM64 with analysis",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-doc-exploit-run` — document-launch detonation: Office/PDF samples in instrumented viewers (lab)
pub static DOC_EXPLOIT_RUN: Spec = Spec {
    tool: "ma-doc-exploit-run",
    subject: "document-launch detonation: Office/PDF samples in instrumented viewers (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-dotnet-analyze` — .NET malware analysis: IL deobfuscation, config, packers
pub static DOTNET_ANALYZE: Spec = Spec {
    tool: "ma-dotnet-analyze",
    subject: ".NET malware analysis: IL deobfuscation, config, packers",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "deobfuscation", sev: "medium", title: "obfuscation artifact", needles: &["eval(", "fromcharcode", "base64", "xor"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-hunt-fleet` — fleet hunting: run rules/IOCs across collected host artifact sets (authorized)
pub static HUNT_FLEET: Spec = Spec {
    tool: "ma-hunt-fleet",
    subject: "fleet hunting: run rules/IOCs across collected host artifact sets (authorized)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "ioc", sev: "high", title: "IOC present in artifact", needles: &["http://", "https://", "\\d{1,3}\\.\\d{1,3}\\.", "domain"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-import-analyze` — import/API-usage analysis: suspicious combos, evasion indicators
pub static IMPORT_ANALYZE: Spec = Spec {
    tool: "ma-import-analyze",
    subject: "import/API-usage analysis: suspicious combos, evasion indicators",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-ioc-extract` — IOC extraction + normalization: IPs, domains, hashes, mutexes from any artifact
pub static IOC_EXTRACT: Spec = Spec {
    tool: "ma-ioc-extract",
    subject: "IOC extraction + normalization: IPs, domains, hashes, mutexes from any artifact",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "ioc", sev: "high", title: "IOC present in artifact", needles: &["http://", "https://", "\\d{1,3}\\.\\d{1,3}\\.", "domain"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-js-deob` — heavy JS deobfuscation: packers, eval chains, browser-context emulation
pub static JS_DEOB: Spec = Spec {
    tool: "ma-js-deob",
    subject: "heavy JS deobfuscation: packers, eval chains, browser-context emulation",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "deobfuscation", sev: "medium", title: "obfuscation artifact", needles: &["eval(", "fromcharcode", "base64", "xor"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-mem-snap-diff` — runtime memory snapshots + diff: unpacked stages, injected code
pub static MEM_SNAP_DIFF: Spec = Spec {
    tool: "ma-mem-snap-diff",
    subject: "runtime memory snapshots + diff: unpacked stages, injected code",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "packed", sev: "medium", title: "packing/entropy indicator", needles: &["upx", "packed", "entropy"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-net-sim` — network simulation for samples: fake DNS/HTTP/IRC responses
pub static NET_SIM: Spec = Spec {
    tool: "ma-net-sim",
    subject: "network simulation for samples: fake DNS/HTTP/IRC responses",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-persistence-observe` — persistence mechanism observation during runs: what the sample installs
pub static PERSISTENCE_OBSERVE: Spec = Spec {
    tool: "ma-persistence-observe",
    subject: "persistence mechanism observation during runs: what the sample installs",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "persistence", sev: "high", title: "persistence mechanism in artifact", needles: &["crontab", "systemd", "run key", "schtasks"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-sandbox` — execution sandbox: isolated VM/container runs with monitoring
pub static SANDBOX: Spec = Spec {
    tool: "ma-sandbox",
    subject: "execution sandbox: isolated VM/container runs with monitoring",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-script-analyze` — script malware analysis: PS/VBA/JS/BAT deobfuscation + behavior
pub static SCRIPT_ANALYZE: Spec = Spec {
    tool: "ma-script-analyze",
    subject: "script malware analysis: PS/VBA/JS/BAT deobfuscation + behavior",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "deobfuscation", sev: "medium", title: "obfuscation artifact", needles: &["eval(", "fromcharcode", "base64", "xor"] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-shellcode-analyze` — shellcode static+emu analysis: syscalls/API resolution, config
pub static SHELLCODE_ANALYZE: Spec = Spec {
    tool: "ma-shellcode-analyze",
    subject: "shellcode static+emu analysis: syscalls/API resolution, config",
    parser: Parser::Json,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "syscall-map", sev: "low", title: "syscall surface in artifact", needles: &["syscall", "int 0x80", "sysenter"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "shellcode", sev: "high", title: "shellcode pattern in artifact", needles: &["\\xfc\\xe8", "\\x90\\x90", "execve"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-similarity` — malware similarity: imphash/ssdeep/TLSH clustering + family tracking
pub static SIMILARITY: Spec = Spec {
    tool: "ma-similarity",
    subject: "malware similarity: imphash/ssdeep/TLSH clustering + family tracking",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-syscall-trace` — syscall-level tracer: Linux (ptrace/seccomp) + Windows (ETW hooks)
pub static SYSCALL_TRACE: Spec = Spec {
    tool: "ma-syscall-trace",
    subject: "syscall-level tracer: Linux (ptrace/seccomp) + Windows (ETW hooks)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "race-condition", sev: "high", title: "non-atomic wager/credit sequence", needles: &["lock", "transaction", "concurrent", "idempot"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "syscall-map", sev: "low", title: "syscall surface in artifact", needles: &["syscall", "int 0x80", "sysenter"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-triage` — binary triage: format, packer detect, imports, entropy, first-pass verdict
pub static TRIAGE: Spec = Spec {
    tool: "ma-triage",
    subject: "binary triage: format, packer detect, imports, entropy, first-pass verdict",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "triage", sev: "low", title: "triage summary of artifact", needles: &["triage", "verdict", "score"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-unpack` — generic unpacker: run-till-OEP heuristics + dump + IAT rebuild (lab)
pub static UNPACK: Spec = Spec {
    tool: "ma-unpack",
    subject: "generic unpacker: run-till-OEP heuristics + dump + IAT rebuild (lab)",
    parser: Parser::Binary,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "evasion", sev: "high", title: "sandbox/AV evasion indicator", needles: &["sleep", "sandbox", "upx", "debugger"] },
        Check { key: "packed", sev: "medium", title: "packing/entropy indicator", needles: &["upx", "packed", "entropy"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-vm-analyze` — VM-protected code analysis support: handler identification
pub static VM_ANALYZE: Spec = Spec {
    tool: "ma-vm-analyze",
    subject: "VM-protected code analysis support: handler identification",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// `ma-yara-scan` — YARA engine (Rust): file/memory/dir scanning, rule packs
pub static YARA_SCAN: Spec = Spec {
    tool: "ma-yara-scan",
    subject: "YARA engine (Rust): file/memory/dir scanning, rule packs",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "yara-match", sev: "high", title: "signature match in artifact", needles: &["rule ", "matched", "yara"] },
    ],
    ports: &[80, 443, 8080],
    device: &[],
};

/// All `ma` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ma-behavior-report", &BEHAVIOR_REPORT),
    ("ma-capa-class", &CAPA_CLASS),
    ("ma-config-extract", &CONFIG_EXTRACT),
    ("ma-decompile-view", &DECOMPILE_VIEW),
    ("ma-deobfuscate", &DEOBFUSCATE),
    ("ma-disasm", &DISASM),
    ("ma-doc-exploit-run", &DOC_EXPLOIT_RUN),
    ("ma-dotnet-analyze", &DOTNET_ANALYZE),
    ("ma-hunt-fleet", &HUNT_FLEET),
    ("ma-import-analyze", &IMPORT_ANALYZE),
    ("ma-ioc-extract", &IOC_EXTRACT),
    ("ma-js-deob", &JS_DEOB),
    ("ma-mem-snap-diff", &MEM_SNAP_DIFF),
    ("ma-net-sim", &NET_SIM),
    ("ma-persistence-observe", &PERSISTENCE_OBSERVE),
    ("ma-sandbox", &SANDBOX),
    ("ma-script-analyze", &SCRIPT_ANALYZE),
    ("ma-shellcode-analyze", &SHELLCODE_ANALYZE),
    ("ma-similarity", &SIMILARITY),
    ("ma-syscall-trace", &SYSCALL_TRACE),
    ("ma-triage", &TRIAGE),
    ("ma-unpack", &UNPACK),
    ("ma-vm-analyze", &VM_ANALYZE),
    ("ma-yara-scan", &YARA_SCAN),
];
