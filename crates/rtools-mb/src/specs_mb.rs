//! Generated specx specs for CAT `mb` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `mb-apk-dynamic` — dynamic runner: install/launch/monitor network+files on test device
pub static APK_DYNAMIC: Spec = Spec {
    tool: "mb-apk-dynamic",
    subject: "dynamic runner: install/launch/monitor network+files on test device",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-apk-pinning` — TLS-pinning & root/tamper detection surface inventory
pub static APK_PINNING: Spec = Spec {
    tool: "mb-apk-pinning",
    subject: "TLS-pinning & root/tamper detection surface inventory",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-apk-repack-lab` — lab repack pipeline: patch (debuggable/pinning-off) + resign own test builds
pub static APK_REPACK_LAB: Spec = Spec {
    tool: "mb-apk-repack-lab",
    subject: "lab repack pipeline: patch (debuggable/pinning-off) + resign own test builds",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "patch-gap", sev: "medium", title: "missing security update evidence", needles: &["missing", "kb", "not installed"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-apk-secrets` — APK secret/resource mining: keys, endpoints, certs, firebase configs
pub static APK_SECRETS: Spec = Spec {
    tool: "mb-apk-secrets",
    subject: "APK secret/resource mining: keys, endpoints, certs, firebase configs",
    parser: Parser::Binary,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-apk-static` — APK static analysis: manifest, permissions, components, signing
pub static APK_STATIC: Spec = Spec {
    tool: "mb-apk-static",
    subject: "APK static analysis: manifest, permissions, components, signing",
    parser: Parser::Json,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "k8s-privileged", sev: "high", title: "privileged / hostPath pod spec", needles: &["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "over-permission", sev: "medium", title: "excessive permission requested", needles: &["permission.", "read_contacts", "access_fine_location"] },
        Check { key: "dex", sev: "low", title: "DEX/APK container in artifact", needles: &["dex", "androidmanifest", "classes.dex"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-apk-taint` — data-flow taint: sources (intents, prefs) → sinks (web, SQL, IPC)
pub static APK_TAINT: Spec = Spec {
    tool: "mb-apk-taint",
    subject: "data-flow taint: sources (intents, prefs) → sinks (web, SQL, IPC)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
        Check { key: "webview-risk", sev: "high", title: "webview / deep-link exposure", needles: &["addjavascriptinterface", "loadurl", "urlscheme", "intent"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-appclip-ext` — App Clips, extensions, watchOS companion surface
pub static APPCLIP_EXT: Spec = Spec {
    tool: "mb-appclip-ext",
    subject: "App Clips, extensions, watchOS companion surface",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-clipboard-sensor` — clipboard/sensor leakage tests (lab device)
pub static CLIPBOARD_SENSOR: Spec = Spec {
    tool: "mb-clipboard-sensor",
    subject: "clipboard/sensor leakage tests (lab device)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-config-audit` — local config/log files: secrets, weak perms, world-writable paths
pub static CONFIG_AUDIT: Spec = Spec {
    tool: "mb-config-audit",
    subject: "local config/log files: secrets, weak perms, world-writable paths",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-desktop-ipc` — local IPC attack surface: named pipes, sockets, XPC, COM
pub static DESKTOP_IPC: Spec = Spec {
    tool: "mb-desktop-ipc",
    subject: "local IPC attack surface: named pipes, sockets, XPC, COM",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "webview-risk", sev: "high", title: "webview / deep-link exposure", needles: &["addjavascriptinterface", "loadurl", "urlscheme", "intent"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-desktop-static` — desktop binary triage (PE/ELF/Mach-O): imports, mitigations, strings
pub static DESKTOP_STATIC: Spec = Spec {
    tool: "mb-desktop-static",
    subject: "desktop binary triage (PE/ELF/Mach-O): imports, mitigations, strings",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "triage", sev: "low", title: "triage summary of artifact", needles: &["triage", "verdict", "score"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-dex-decompile` — DEX→smali→Java-like decompiler (Rust engine)
pub static DEX_DECOMPILE: Spec = Spec {
    tool: "mb-dex-decompile",
    subject: "DEX→smali→Java-like decompiler (Rust engine)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "dex", sev: "low", title: "DEX/APK container in artifact", needles: &["dex", "androidmanifest", "classes.dex"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-dotnet-client` — .NET client analysis: IL decomp, obfuscation, remoting/WCF surface
pub static DOTNET_CLIENT: Spec = Spec {
    tool: "mb-dotnet-client",
    subject: ".NET client analysis: IL decomp, obfuscation, remoting/WCF surface",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "deobfuscation", sev: "medium", title: "obfuscation artifact", needles: &["eval(", "fromcharcode", "base64", "xor"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-electron-audit` — Electron app audit: nodeIntegration, contextIsolation, preload
pub static ELECTRON_AUDIT: Spec = Spec {
    tool: "mb-electron-audit",
    subject: "Electron app audit: nodeIntegration, contextIsolation, preload",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-frida-class-rust` — Rust-native runtime instrumentation engine (lab builds/devices)
pub static FRIDA_CLASS_RUST: Spec = Spec {
    tool: "mb-frida-class-rust",
    subject: "Rust-native runtime instrumentation engine (lab builds/devices)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
        Check { key: "native-lib", sev: "medium", title: "native library in artifact", needles: &["elF", "jni", "libc.so"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-fs-monitor` — app file-system behavior: writes, perms, world-readable artifacts
pub static FS_MONITOR: Spec = Spec {
    tool: "mb-fs-monitor",
    subject: "app file-system behavior: writes, perms, world-readable artifacts",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ios-dynamic` — dynamic run on test device: traffic, files, pasteboard
pub static IOS_DYNAMIC: Spec = Spec {
    tool: "mb-ios-dynamic",
    subject: "dynamic run on test device: traffic, files, pasteboard",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ios-pinning` — TLS pinning surface inventory (NSURLSession/TrustKit/native)
pub static IOS_PINNING: Spec = Spec {
    tool: "mb-ios-pinning",
    subject: "TLS pinning surface inventory (NSURLSession/TrustKit/native)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "native-lib", sev: "medium", title: "native library in artifact", needles: &["elF", "jni", "libc.so"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ios-privacy` — privacy manifest & permission usage audit
pub static IOS_PRIVACY: Spec = Spec {
    tool: "mb-ios-privacy",
    subject: "privacy manifest & permission usage audit",
    parser: Parser::Json,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "pii-exposure", sev: "high", title: "personal data present in artifact", needles: &["passport", "ssn", "date of birth", "national id"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "k8s-privileged", sev: "high", title: "privileged / hostPath pod spec", needles: &["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "over-permission", sev: "medium", title: "excessive permission requested", needles: &["permission.", "read_contacts", "access_fine_location"] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ios-secrets` — secret/endpoint mining in IPA: strings, plists, frameworks
pub static IOS_SECRETS: Spec = Spec {
    tool: "mb-ios-secrets",
    subject: "secret/endpoint mining in IPA: strings, plists, frameworks",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ipa-static` — IPA static analysis: Info.plist, entitlements, ATS, binary
pub static IPA_STATIC: Spec = Spec {
    tool: "mb-ipa-static",
    subject: "IPA static analysis: Info.plist, entitlements, ATS, binary",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "macho", sev: "low", title: "Mach-O/iOS binary in artifact", needles: &["mach-o", "cafebabe", "lc_"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-ipc-attack` — Android IPC testing: intents to exported activities/services/receivers (lab device)
pub static IPC_ATTACK: Spec = Spec {
    tool: "mb-ipc-attack",
    subject: "Android IPC testing: intents to exported activities/services/receivers (lab device)",
    parser: Parser::Json,
    artifact_arg: "export",
    hint: "--export <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "webview-risk", sev: "high", title: "webview / deep-link exposure", needles: &["addjavascriptinterface", "loadurl", "urlscheme", "intent"] },
        Check { key: "dex", sev: "low", title: "DEX/APK container in artifact", needles: &["dex", "androidmanifest", "classes.dex"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-jailbreak-detect` — jailbreak/tamper-detection inventory & strength review
pub static JAILBREAK_DETECT: Spec = Spec {
    tool: "mb-jailbreak-detect",
    subject: "jailbreak/tamper-detection inventory & strength review",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-java-client` — Java client analysis: JAR decomp, RMI/serialization surface
pub static JAVA_CLIENT: Spec = Spec {
    tool: "mb-java-client",
    subject: "Java client analysis: JAR decomp, RMI/serialization surface",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-keychain-audit` — keychain accessibility-class review (from binary analysis)
pub static KEYCHAIN_AUDIT: Spec = Spec {
    tool: "mb-keychain-audit",
    subject: "keychain accessibility-class review (from binary analysis)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "key-storage", sev: "medium", title: "key storage usage in artifact", needles: &["keychain", "keystore", "encryptedsharedpreferences"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-macho-analyze` — Mach-O deep analysis: segments, symbols, Objective-C metadata
pub static MACHO_ANALYZE: Spec = Spec {
    tool: "mb-macho-analyze",
    subject: "Mach-O deep analysis: segments, symbols, Objective-C metadata",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-manifest-audit` — manifest deep audit: exported components, deeplinks, task hijacks
pub static MANIFEST_AUDIT: Spec = Spec {
    tool: "mb-manifest-audit",
    subject: "manifest deep audit: exported components, deeplinks, task hijacks",
    parser: Parser::Json,
    artifact_arg: "export",
    hint: "--export <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "k8s-privileged", sev: "high", title: "privileged / hostPath pod spec", needles: &["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"] },
        Check { key: "over-permission", sev: "medium", title: "excessive permission requested", needles: &["permission.", "read_contacts", "access_fine_location"] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-method-trace` — targeted method tracing for auth/crypto flows (via mb instrumentation)
pub static METHOD_TRACE: Spec = Spec {
    tool: "mb-method-trace",
    subject: "targeted method tracing for auth/crypto flows (via mb instrumentation)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-native-scan` — native lib analysis: JNI surface, hardcoded keys, memory-corruption flags
pub static NATIVE_SCAN: Spec = Spec {
    tool: "mb-native-scan",
    subject: "native lib analysis: JNI surface, hardcoded keys, memory-corruption flags",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-protocol-client` — thick-client custom protocol analysis: message format reverse engineering
pub static PROTOCOL_CLIENT: Spec = Spec {
    tool: "mb-protocol-client",
    subject: "thick-client custom protocol analysis: message format reverse engineering",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-update-audit` — update-mechanism security: signing, channels, MITM resistance
pub static UPDATE_AUDIT: Spec = Spec {
    tool: "mb-update-audit",
    subject: "update-mechanism security: signing, channels, MITM resistance",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "update-check", sev: "medium", title: "update mechanism in artifact", needles: &["update", "ota", "version"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-urlscheme` — URL-scheme & universal-link attack surface
pub static URLSCHEME: Spec = Spec {
    tool: "mb-urlscheme",
    subject: "URL-scheme & universal-link attack surface",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `mb-webview-audit` — WebView security: JS bridges, universal links, file access
pub static WEBVIEW_AUDIT: Spec = Spec {
    tool: "mb-webview-audit",
    subject: "WebView security: JS bridges, universal links, file access",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
        Check { key: "webview-risk", sev: "high", title: "webview / deep-link exposure", needles: &["addjavascriptinterface", "loadurl", "urlscheme", "intent"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// All `mb` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("mb-apk-dynamic", &APK_DYNAMIC),
    ("mb-apk-pinning", &APK_PINNING),
    ("mb-apk-repack-lab", &APK_REPACK_LAB),
    ("mb-apk-secrets", &APK_SECRETS),
    ("mb-apk-static", &APK_STATIC),
    ("mb-apk-taint", &APK_TAINT),
    ("mb-appclip-ext", &APPCLIP_EXT),
    ("mb-clipboard-sensor", &CLIPBOARD_SENSOR),
    ("mb-config-audit", &CONFIG_AUDIT),
    ("mb-desktop-ipc", &DESKTOP_IPC),
    ("mb-desktop-static", &DESKTOP_STATIC),
    ("mb-dex-decompile", &DEX_DECOMPILE),
    ("mb-dotnet-client", &DOTNET_CLIENT),
    ("mb-electron-audit", &ELECTRON_AUDIT),
    ("mb-frida-class-rust", &FRIDA_CLASS_RUST),
    ("mb-fs-monitor", &FS_MONITOR),
    ("mb-ios-dynamic", &IOS_DYNAMIC),
    ("mb-ios-pinning", &IOS_PINNING),
    ("mb-ios-privacy", &IOS_PRIVACY),
    ("mb-ios-secrets", &IOS_SECRETS),
    ("mb-ipa-static", &IPA_STATIC),
    ("mb-ipc-attack", &IPC_ATTACK),
    ("mb-jailbreak-detect", &JAILBREAK_DETECT),
    ("mb-java-client", &JAVA_CLIENT),
    ("mb-keychain-audit", &KEYCHAIN_AUDIT),
    ("mb-macho-analyze", &MACHO_ANALYZE),
    ("mb-manifest-audit", &MANIFEST_AUDIT),
    ("mb-method-trace", &METHOD_TRACE),
    ("mb-native-scan", &NATIVE_SCAN),
    ("mb-protocol-client", &PROTOCOL_CLIENT),
    ("mb-update-audit", &UPDATE_AUDIT),
    ("mb-urlscheme", &URLSCHEME),
    ("mb-webview-audit", &WEBVIEW_AUDIT),
];
