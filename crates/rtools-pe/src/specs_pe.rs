//! Generated specx specs for CAT `pe` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `pe-browser-creds` — browser credential/cookie stores (authorized users/devices)
pub static BROWSER_CREDS: Spec = Spec {
    tool: "pe-browser-creds",
    subject: "browser credential/cookie stores (authorized users/devices)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-c2-core` — agent/server C2 core: session mgmt, tasking, logging
pub static C2_CORE: Spec = Spec {
    tool: "pe-c2-core",
    subject: "agent/server C2 core: session mgmt, tasking, logging",
    parser: Parser::Text,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-c2-icmp` — ICMP channel for validation in lab segments
pub static C2_ICMP: Spec = Spec {
    tool: "pe-c2-icmp",
    subject: "ICMP channel for validation in lab segments",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-c2-p2p` — peer-to-peer agent mesh (SMB/TCP named pipes, lab)
pub static C2_P2P: Spec = Spec {
    tool: "pe-c2-p2p",
    subject: "peer-to-peer agent mesh (SMB/TCP named pipes, lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "smb-anon", sev: "medium", title: "anonymous SMB/null-session exposure", needles: &["ipc$", "null session", "anonymous logon"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-c2-websocket` — WebSocket/wss channel (blends with app traffic on shared ports)
pub static C2_WEBSOCKET: Spec = Spec {
    tool: "pe-c2-websocket",
    subject: "WebSocket/wss channel (blends with app traffic on shared ports)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "smb-anon", sev: "medium", title: "anonymous SMB/null-session exposure", needles: &["ipc$", "null session", "anonymous logon"] },
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-container-breakout-audit` — container escape surface from inside: caps, mounts, sockets
pub static CONTAINER_BREAKOUT_AUDIT: Spec = Spec {
    tool: "pe-container-breakout-audit",
    subject: "container escape surface from inside: caps, mounts, sockets",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-cred-harvest-linux` — Linux credential hunting: shadow readability, history files, configs, keys
pub static CRED_HARVEST_LINUX: Spec = Spec {
    tool: "pe-cred-harvest-linux",
    subject: "Linux credential hunting: shadow readability, history files, configs, keys",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-cred-harvest-win` — Windows credential hunting: SAM/LSA scope review (authorized hosts), saved creds, DPAPI
pub static CRED_HARVEST_WIN: Spec = Spec {
    tool: "pe-cred-harvest-win",
    subject: "Windows credential hunting: SAM/LSA scope review (authorized hosts), saved creds, DPAPI",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-cred-vault` — engagement credential vault: sealed store, usage tracking, rotation workflow
pub static CRED_VAULT: Spec = Spec {
    tool: "pe-cred-vault",
    subject: "engagement credential vault: sealed store, usage tracking, rotation workflow",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "key-storage", sev: "medium", title: "key storage usage in artifact", needles: &["keychain", "keystore", "encryptedsharedpreferences"] },
        Check { key: "update-check", sev: "medium", title: "update mechanism in artifact", needles: &["update", "ota", "version"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-cron-audit` — cron/systemd timer abuse surface: writable scripts, PATH issues
pub static CRON_AUDIT: Spec = Spec {
    tool: "pe-cron-audit",
    subject: "cron/systemd timer abuse surface: writable scripts, PATH issues",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "persistence", sev: "high", title: "persistence mechanism in artifact", needles: &["crontab", "systemd", "run key", "schtasks"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-dlp-test` — DLP effectiveness battery: encoding, chunking, channel variance
pub static DLP_TEST: Spec = Spec {
    tool: "pe-dlp-test",
    subject: "DLP effectiveness battery: encoding, chunking, channel variance",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-dns-tunnel` — DNS tunneling channel (lab/emulation)
pub static DNS_TUNNEL: Spec = Spec {
    tool: "pe-dns-tunnel",
    subject: "DNS tunneling channel (lab/emulation)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-exfil-cloud-sim` — exfil-to-cloud-storage simulation (own buckets)
pub static EXFIL_CLOUD_SIM: Spec = Spec {
    tool: "pe-exfil-cloud-sim",
    subject: "exfil-to-cloud-storage simulation (own buckets)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "public-storage", sev: "high", title: "public / anonymous storage access", needles: &["public-read", "allusers", "anonymous", "principal: \"*\""] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-exfil-dns-sim` — DNS-exfil simulation with canary domains
pub static EXFIL_DNS_SIM: Spec = Spec {
    tool: "pe-exfil-dns-sim",
    subject: "DNS-exfil simulation with canary domains",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-exfil-mail-sim` — email-channel exfil simulation (own mailboxes)
pub static EXFIL_MAIL_SIM: Spec = Spec {
    tool: "pe-exfil-mail-sim",
    subject: "email-channel exfil simulation (own mailboxes)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-history-mining` — shell/console history mining for secrets/commands
pub static HISTORY_MINING: Spec = Spec {
    tool: "pe-history-mining",
    subject: "shell/console history mining for secrets/commands",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "user-history", sev: "medium", title: "user activity history in artifact", needles: &["history", "recent", "recentdocs", "psreadline"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-http-tunnel` — HTTP(S) tunneling for restricted egress (authorized)
pub static HTTP_TUNNEL: Spec = Spec {
    tool: "pe-http-tunnel",
    subject: "HTTP(S) tunneling for restricted egress (authorized)",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-icmp-tunnel` — ICMP tunnel (lab)
pub static ICMP_TUNNEL: Spec = Spec {
    tool: "pe-icmp-tunnel",
    subject: "ICMP tunnel (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-implant-forge` — agent builder: per-host locked, watermarked, expiring implants
pub static IMPLANT_FORGE: Spec = Spec {
    tool: "pe-implant-forge",
    subject: "agent builder: per-host locked, watermarked, expiring implants",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-kernel-exploit-map` — kernel version → known-exploit mapping
pub static KERNEL_EXPLOIT_MAP: Spec = Spec {
    tool: "pe-kernel-exploit-map",
    subject: "kernel version → known-exploit mapping",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-keychain-dump` — macOS keychain review (authorized)
pub static KEYCHAIN_DUMP: Spec = Spec {
    tool: "pe-keychain-dump",
    subject: "macOS keychain review (authorized)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "key-storage", sev: "medium", title: "key storage usage in artifact", needles: &["keychain", "keystore", "encryptedsharedpreferences"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-linprivesc` — Linux privesc checklist engine: SUID, caps, sudo, cron, NFS, writable paths
pub static LINPRIVESC: Spec = Spec {
    tool: "pe-linprivesc",
    subject: "Linux privesc checklist engine: SUID, caps, sudo, cron, NFS, writable paths",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "persistence", sev: "high", title: "persistence mechanism in artifact", needles: &["crontab", "systemd", "run key", "schtasks"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-lsass-scope` — LSASS-access feasibility + detection validation (no silent dumping)
pub static LSASS_SCOPE: Spec = Spec {
    tool: "pe-lsass-scope",
    subject: "LSASS-access feasibility + detection validation (no silent dumping)",
    parser: Parser::Dir,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-pivot-map` — pivot topology visualizer: who reaches what via which hop
pub static PIVOT_MAP: Spec = Spec {
    tool: "pe-pivot-map",
    subject: "pivot topology visualizer: who reaches what via which hop",
    parser: Parser::Text,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-route-inject-lab` — route advertisement abuse demo (lab: RIP/OSPF concepts)
pub static ROUTE_INJECT_LAB: Spec = Spec {
    tool: "pe-route-inject-lab",
    subject: "route advertisement abuse demo (lab: RIP/OSPF concepts)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-ssh-agent-abuse` — SSH agent forwarding/hijack surface review
pub static SSH_AGENT_ABUSE: Spec = Spec {
    tool: "pe-ssh-agent-abuse",
    subject: "SSH agent forwarding/hijack surface review",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-sudo-audit` — sudo rules deep review: wildcards, env_keep, LD_PRELOAD paths
pub static SUDO_AUDIT: Spec = Spec {
    tool: "pe-sudo-audit",
    subject: "sudo rules deep review: wildcards, env_keep, LD_PRELOAD paths",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-suid-audit` — SUID/capability binary audit: GTFO mappings, custom binaries
pub static SUID_AUDIT: Spec = Spec {
    tool: "pe-suid-audit",
    subject: "SUID/capability binary audit: GTFO mappings, custom binaries",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-token-harvest` — cloud/app tokens on hosts: .aws, .azure, .kube, env files
pub static TOKEN_HARVEST: Spec = Spec {
    tool: "pe-token-harvest",
    subject: "cloud/app tokens on hosts: .aws, .azure, .kube, env files",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "k8s-privileged", sev: "high", title: "privileged / hostPath pod spec", needles: &["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"] },
        Check { key: "app-secret", sev: "high", title: "application secret/certificate in artifact", needles: &["client_secret", "tenant", "serviceprincipal"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-vlan-hop-lab` — VLAN-hopping demonstration (lab switches)
pub static VLAN_HOP_LAB: Spec = Spec {
    tool: "pe-vlan-hop-lab",
    subject: "VLAN-hopping demonstration (lab switches)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// `pe-wifi-cred-harvest` — saved WiFi credentials (authorized hosts)
pub static WIFI_CRED_HARVEST: Spec = Spec {
    tool: "pe-wifi-cred-harvest",
    subject: "saved WiFi credentials (authorized hosts)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
        Check { key: "wireless", sev: "medium", title: "wireless credential / config in artifact", needles: &["ssid", "wpa", "psk", "wlan"] },
    ],
    ports: &[22, 445, 3389, 5985, 8080],
    device: &["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
};

/// All `pe` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("pe-browser-creds", &BROWSER_CREDS),
    ("pe-c2-core", &C2_CORE),
    ("pe-c2-icmp", &C2_ICMP),
    ("pe-c2-p2p", &C2_P2P),
    ("pe-c2-websocket", &C2_WEBSOCKET),
    ("pe-container-breakout-audit", &CONTAINER_BREAKOUT_AUDIT),
    ("pe-cred-harvest-linux", &CRED_HARVEST_LINUX),
    ("pe-cred-harvest-win", &CRED_HARVEST_WIN),
    ("pe-cred-vault", &CRED_VAULT),
    ("pe-cron-audit", &CRON_AUDIT),
    ("pe-dlp-test", &DLP_TEST),
    ("pe-dns-tunnel", &DNS_TUNNEL),
    ("pe-exfil-cloud-sim", &EXFIL_CLOUD_SIM),
    ("pe-exfil-dns-sim", &EXFIL_DNS_SIM),
    ("pe-exfil-mail-sim", &EXFIL_MAIL_SIM),
    ("pe-history-mining", &HISTORY_MINING),
    ("pe-http-tunnel", &HTTP_TUNNEL),
    ("pe-icmp-tunnel", &ICMP_TUNNEL),
    ("pe-implant-forge", &IMPLANT_FORGE),
    ("pe-kernel-exploit-map", &KERNEL_EXPLOIT_MAP),
    ("pe-keychain-dump", &KEYCHAIN_DUMP),
    ("pe-linprivesc", &LINPRIVESC),
    ("pe-lsass-scope", &LSASS_SCOPE),
    ("pe-pivot-map", &PIVOT_MAP),
    ("pe-route-inject-lab", &ROUTE_INJECT_LAB),
    ("pe-ssh-agent-abuse", &SSH_AGENT_ABUSE),
    ("pe-sudo-audit", &SUDO_AUDIT),
    ("pe-suid-audit", &SUID_AUDIT),
    ("pe-token-harvest", &TOKEN_HARVEST),
    ("pe-vlan-hop-lab", &VLAN_HOP_LAB),
    ("pe-wifi-cred-harvest", &WIFI_CRED_HARVEST),
];
