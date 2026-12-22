//! Generated specx specs for CAT `pw` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `pw-archive-crack` — archive/document password recovery: ZIP/RAR/7z/PDF/Office
pub static ARCHIVE_CRACK: Spec = Spec {
    tool: "pw-archive-crack",
    subject: "archive/document password recovery: ZIP/RAR/7z/PDF/Office",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-brute-db` — database-login testing (pairs with db-sqlbrute)
pub static BRUTE_DB: Spec = Spec {
    tool: "pw-brute-db",
    subject: "database-login testing (pairs with db-sqlbrute)",
    parser: Parser::Text,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-brute-http` — HTTP form/API brute force with WAF-awareness
pub static BRUTE_HTTP: Spec = Spec {
    tool: "pw-brute-http",
    subject: "HTTP form/API brute force with WAF-awareness",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-brute-proto` — protocol brute: SSH/FTP/SMB/RDP/VNC/Telnet with pacing
pub static BRUTE_PROTO: Spec = Spec {
    tool: "pw-brute-proto",
    subject: "protocol brute: SSH/FTP/SMB/RDP/VNC/Telnet with pacing",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "smb-anon", sev: "medium", title: "anonymous SMB/null-session exposure", needles: &["ipc$", "null session", "anonymous logon"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-combo-clean` — combolist processing: dedup, normalize, source-tag (engagement-lawful lists)
pub static COMBO_CLEAN: Spec = Spec {
    tool: "pw-combo-clean",
    subject: "combolist processing: dedup, normalize, source-tag (engagement-lawful lists)",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-crack-gpu` — GPU compute backend via wgpu (Vulkan/Metal/DX — pure Rust stack)
pub static CRACK_GPU: Spec = Spec {
    tool: "pw-crack-gpu",
    subject: "GPU compute backend via wgpu (Vulkan/Metal/DX — pure Rust stack)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-credstuff-sim` — credential-stuffing simulation: breach-combos vs own login (authorized measurement)
pub static CREDSTUFF_SIM: Spec = Spec {
    tool: "pw-credstuff-sim",
    subject: "credential-stuffing simulation: breach-combos vs own login (authorized measurement)",
    parser: Parser::Hashes,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-hashid` — hash/encoding identification: 300+ formats with confidence
pub static HASHID: Spec = Spec {
    tool: "pw-hashid",
    subject: "hash/encoding identification: 300+ formats with confidence",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-keystore-crack` — keystore cracking: JKS/PKCS12/SSH keys/KDBX
pub static KEYSTORE_CRACK: Spec = Spec {
    tool: "pw-keystore-crack",
    subject: "keystore cracking: JKS/PKCS12/SSH keys/KDBX",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "key-storage", sev: "medium", title: "key storage usage in artifact", needles: &["keychain", "keystore", "encryptedsharedpreferences"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-krb-crack` — Kerberos ticket cracking: RC4/AES etypes from ad-* roasts
pub static KRB_CRACK: Spec = Spec {
    tool: "pw-krb-crack",
    subject: "Kerberos ticket cracking: RC4/AES etypes from ad-* roasts",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ticket-material", sev: "high", title: "Kerberos ticket material found in artifact", needles: &["krbtgt", "ticket.kirbi", "0x6082", "tgt"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-markov-train` — markov-chain model training on corpora for candidate generation
pub static MARKOV_TRAIN: Spec = Spec {
    tool: "pw-markov-train",
    subject: "markov-chain model training on corpora for candidate generation",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-spray` — password spraying: many users × few passwords, lockout-aware
pub static SPRAY: Spec = Spec {
    tool: "pw-spray",
    subject: "password spraying: many users × few passwords, lockout-aware",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "spray", sev: "medium", title: "spray target list in artifact", needles: &["users", "password", "spray"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// `pw-wifi-crack` — WPA handshake/PMKID cracking (from wf-* captures)
pub static WIFI_CRACK: Spec = Spec {
    tool: "pw-wifi-crack",
    subject: "WPA handshake/PMKID cracking (from wf-* captures)",
    parser: Parser::Pcap,
    artifact_arg: "pcap",
    hint: "--pcap <path> | --target <host>",
    checks: &[
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "!eapol", sev: "medium", title: "no EAPOL/handshake frames in the capture", needles: &["0x888e", "eapol", "pmkid"] },
    ],
    ports: &[22, 80, 443, 445, 3389, 3306, 5432, 21],
    device: &[],
};

/// All `pw` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("pw-archive-crack", &ARCHIVE_CRACK),
    ("pw-brute-db", &BRUTE_DB),
    ("pw-brute-http", &BRUTE_HTTP),
    ("pw-brute-proto", &BRUTE_PROTO),
    ("pw-combo-clean", &COMBO_CLEAN),
    ("pw-crack-gpu", &CRACK_GPU),
    ("pw-credstuff-sim", &CREDSTUFF_SIM),
    ("pw-hashid", &HASHID),
    ("pw-keystore-crack", &KEYSTORE_CRACK),
    ("pw-krb-crack", &KRB_CRACK),
    ("pw-markov-train", &MARKOV_TRAIN),
    ("pw-spray", &SPRAY),
    ("pw-wifi-crack", &WIFI_CRACK),
];
