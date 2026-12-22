//! Generated specx specs for CAT `ad` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ad-aclpath` — ACL/ACE attack-path analyzer: GenericAll/WriteDacl/Owns chains
pub static ACLPATH: Spec = Spec {
    tool: "ad-aclpath",
    subject: "ACL/ACE attack-path analyzer: GenericAll/WriteDacl/Owns chains",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-asreproast` — AS-REP roastable accounts (no preauth) + roast
pub static ASREPROAST: Spec = Spec {
    tool: "ad-asreproast",
    subject: "AS-REP roastable accounts (no preauth) + roast",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "preauth-off", sev: "high", title: "accounts with pre-authentication disabled", needles: &["dontreqpreauth", "preauth", "as-rep"] },
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-atexec` — scheduled-task execution (authorized)
pub static ATEXEC: Spec = Spec {
    tool: "ad-atexec",
    subject: "scheduled-task execution (authorized)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-bloodhound` — BloodHound-compatible collector (Rust) + native graph ingest
pub static BLOODHOUND: Spec = Spec {
    tool: "ad-bloodhound",
    subject: "BloodHound-compatible collector (Rust) + native graph ingest",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "bh-collector", sev: "low", title: "BloodHound collector output in artifact", needles: &["bloodhound", "sharphound", "meta.tag"] },
        Check { key: "native-lib", sev: "medium", title: "native library in artifact", needles: &["elF", "jni", "libc.so"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-cert-req` — certificate request/issuance testing on authorized templates (lab validation)
pub static CERT_REQ: Spec = Spec {
    tool: "ad-cert-req",
    subject: "certificate request/issuance testing on authorized templates (lab validation)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-credhunt-local` — local credential hunting: unattend.xml, saved creds, config files
pub static CREDHUNT_LOCAL: Spec = Spec {
    tool: "ad-credhunt-local",
    subject: "local credential hunting: unattend.xml, saved creds, config files",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-dcom-exec` — DCOM lateral movement (MMC20/ShellWindows) in lab scope
pub static DCOM_EXEC: Spec = Spec {
    tool: "ad-dcom-exec",
    subject: "DCOM lateral movement (MMC20/ShellWindows) in lab scope",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "remote-exec-path", sev: "high", title: "remote-execution path in artifact", needles: &["win32_process", "dcom", "atexec", "malicious"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-dcsync-audit` — replication-rights exposure: who holds DCSync-equivalent rights
pub static DCSYNC_AUDIT: Spec = Spec {
    tool: "ad-dcsync-audit",
    subject: "replication-rights exposure: who holds DCSync-equivalent rights",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "dcsync-right", sev: "high", title: "DCSync-capable rights granted", needles: &["ds-replication-get-changes", "replicating directory", "dcsync"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-delegation-abuse` — constrained/RBCD delegation exploitation paths (authorized chains)
pub static DELEGATION_ABUSE: Spec = Spec {
    tool: "ad-delegation-abuse",
    subject: "constrained/RBCD delegation exploitation paths (authorized chains)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "delegation", sev: "high", title: "unconstrained/constrained delegation configured", needles: &["trustedfordelegation", "trusteetoauth", "unconstrained"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-dllhijack` — DLL search-order hijack surface scan
pub static DLLHIJACK: Spec = Spec {
    tool: "ad-dllhijack",
    subject: "DLL search-order hijack surface scan",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-esc-scan` — ADCS template misconfig scanner: ESC1–ESC15-class conditions
pub static ESC_SCAN: Spec = Spec {
    tool: "ad-esc-scan",
    subject: "ADCS template misconfig scanner: ESC1–ESC15-class conditions",
    parser: Parser::Text,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-exchange-spray` — OWA/EWS password spray (lockout-aware, authorized)
pub static EXCHANGE_SPRAY: Spec = Spec {
    tool: "ad-exchange-spray",
    subject: "OWA/EWS password spray (lockout-aware, authorized)",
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
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-gpoaudit` — GPO security: dangerous settings, password-in-GPP (cpassword), restricted groups
pub static GPOAUDIT: Spec = Spec {
    tool: "ad-gpoaudit",
    subject: "GPO security: dangerous settings, password-in-GPP (cpassword), restricted groups",
    parser: Parser::Json,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "gpo-policy", sev: "medium", title: "GPO settings of interest in artifact", needles: &["cpassword", "grouppolicy", "gpresult"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-groupmine` — group nesting expansion + privileged-group membership monitor
pub static GROUPMINE: Spec = Spec {
    tool: "ad-groupmine",
    subject: "group nesting expansion + privileged-group membership monitor",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-kerb-brute` — Kerberos password spray (pre-auth) with lockout model
pub static KERB_BRUTE: Spec = Spec {
    tool: "ad-kerb-brute",
    subject: "Kerberos password spray (pre-auth) with lockout model",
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
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-kerb-policy` — Kerberos policy/crypto audit: encryption types, ticket lifetimes, krbtgt rotation age
pub static KERB_POLICY: Spec = Spec {
    tool: "ad-kerb-policy",
    subject: "Kerberos policy/crypto audit: encryption types, ticket lifetimes, krbtgt rotation age",
    parser: Parser::Text,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "ticket-material", sev: "high", title: "Kerberos ticket material found in artifact", needles: &["krbtgt", "ticket.kirbi", "0x6082", "tgt"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "update-check", sev: "medium", title: "update mechanism in artifact", needles: &["update", "ota", "version"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-kerberoast` — request service tickets for SPN accounts + offline-crack handoff
pub static KERBEROAST: Spec = Spec {
    tool: "ad-kerberoast",
    subject: "request service tickets for SPN accounts + offline-crack handoff",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "spn-records", sev: "medium", title: "kerberoastable SPN records in artifact", needles: &["servicename", "serviceprincipalname", "spn"] },
        Check { key: "ticket-material", sev: "high", title: "Kerberos ticket material found in artifact", needles: &["krbtgt", "ticket.kirbi", "0x6082", "tgt"] },
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-kerbevent` — Kerberos telemetry validation: do SOC rules fire on roast/canary activity (purple team)
pub static KERBEVENT: Spec = Spec {
    tool: "ad-kerbevent",
    subject: "Kerberos telemetry validation: do SOC rules fire on roast/canary activity (purple team)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-ntlmrelay-adcs` — ADCS web-endpoint relay *path* audit (no relaying — surface only)
pub static NTLMRELAY_ADCS: Spec = Spec {
    tool: "ad-ntlmrelay-adcs",
    subject: "ADCS web-endpoint relay *path* audit (no relaying — surface only)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "smb-signing-off", sev: "high", title: "SMB signing not required (relay path open)", needles: &["!requiresecuritysignature", "signing:false", "smbsigningdisabled"] },
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-passthehash` — NTLM pass-the-hash authentication (authorized creds from findings)
pub static PASSTHEHASH: Spec = Spec {
    tool: "ad-passthehash",
    subject: "NTLM pass-the-hash authentication (authorized creds from findings)",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-patchgap` — missing-patch analysis vs exploit DB
pub static PATCHGAP: Spec = Spec {
    tool: "ad-patchgap",
    subject: "missing-patch analysis vs exploit DB",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "patch-gap", sev: "medium", title: "missing security update evidence", needles: &["missing", "kb", "not installed"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-pkinit-audit` — PKINIT/smartcard posture: Cert Publishers, EKU requirements
pub static PKINIT_AUDIT: Spec = Spec {
    tool: "ad-pkinit-audit",
    subject: "PKINIT/smartcard posture: Cert Publishers, EKU requirements",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
        Check { key: "pkinit-mapping", sev: "medium", title: "PKINIT / altSecID mapping present", needles: &["pkinit", "altscid", "kdc_eku"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-preauth-scan` — accounts without Kerberos pre-auth + AS-REP surface sweeps
pub static PREAUTH_SCAN: Spec = Spec {
    tool: "ad-preauth-scan",
    subject: "accounts without Kerberos pre-auth + AS-REP surface sweeps",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "preauth-off", sev: "high", title: "accounts with pre-authentication disabled", needles: &["dontreqpreauth", "preauth", "as-rep"] },
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-registry-audit` — registry privesc surface: autoruns, Image File Execution Options, weak key ACLs
pub static REGISTRY_AUDIT: Spec = Spec {
    tool: "ad-registry-audit",
    subject: "registry privesc surface: autoruns, Image File Execution Options, weak key ACLs",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-sccm-abuse-lab` — SCCM takeover-path validation in lab scope
pub static SCCM_ABUSE_LAB: Spec = Spec {
    tool: "ad-sccm-abuse-lab",
    subject: "SCCM takeover-path validation in lab scope",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "remote-exec-path", sev: "high", title: "remote-execution path in artifact", needles: &["win32_process", "dcom", "atexec", "malicious"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-smbrelay-audit` — SMB relay *path* audit: signing-disabled hosts, relayable services (no relaying)
pub static SMBRELAY_AUDIT: Spec = Spec {
    tool: "ad-smbrelay-audit",
    subject: "SMB relay *path* audit: signing-disabled hosts, relayable services (no relaying)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "smb-signing-off", sev: "high", title: "SMB signing not required (relay path open)", needles: &["!requiresecuritysignature", "signing:false", "smbsigningdisabled"] },
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "smb-anon", sev: "medium", title: "anonymous SMB/null-session exposure", needles: &["ipc$", "null session", "anonymous logon"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-svc-abuse` — service misconfig exploitation: unquoted paths, weak ACLs, binary hijack (own test service)
pub static SVC_ABUSE: Spec = Spec {
    tool: "ad-svc-abuse",
    subject: "service misconfig exploitation: unquoted paths, weak ACLs, binary hijack (own test service)",
    parser: Parser::Binary,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-tgt-forge-audit` — golden/silver ticket *detection validation* (canary tickets in lab)
pub static TGT_FORGE_AUDIT: Spec = Spec {
    tool: "ad-tgt-forge-audit",
    subject: "golden/silver ticket *detection validation* (canary tickets in lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ticket-material", sev: "high", title: "Kerberos ticket material found in artifact", needles: &["krbtgt", "ticket.kirbi", "0x6082", "tgt"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-ticketmgr` — ticket lifecycle toolbox: request, renew, pass-the-ticket in lab, ccache/kirbi convert
pub static TICKETMGR: Spec = Spec {
    tool: "ad-ticketmgr",
    subject: "ticket lifecycle toolbox: request, renew, pass-the-ticket in lab, ccache/kirbi convert",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ticket-material", sev: "high", title: "Kerberos ticket material found in artifact", needles: &["krbtgt", "ticket.kirbi", "0x6082", "tgt"] },
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-token-audit` — token/impersonation surface: SeImpersonate/SeAssignPrimaryToken + potato-class feasibility
pub static TOKEN_AUDIT: Spec = Spec {
    tool: "ad-token-audit",
    subject: "token/impersonation surface: SeImpersonate/SeAssignPrimaryToken + potato-class feasibility",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-userenum` — user enumeration via Kerberos AS-REQ timing/error (no-auth, throttled)
pub static USERENUM: Spec = Spec {
    tool: "ad-userenum",
    subject: "user enumeration via Kerberos AS-REQ timing/error (no-auth, throttled)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-winprivesc` — local privesc checklist engine: services, permissions, tokens, patches
pub static WINPRIVESC: Spec = Spec {
    tool: "ad-winprivesc",
    subject: "local privesc checklist engine: services, permissions, tokens, patches",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "patch-gap", sev: "medium", title: "missing security update evidence", needles: &["missing", "kb", "not installed"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// `ad-wmi-persist-audit` — WMI subscription/persistence *detection* on owned hosts
pub static WMI_PERSIST_AUDIT: Spec = Spec {
    tool: "ad-wmi-persist-audit",
    subject: "WMI subscription/persistence *detection* on owned hosts",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "remote-exec-path", sev: "high", title: "remote-execution path in artifact", needles: &["win32_process", "dcom", "atexec", "malicious"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "persistence", sev: "high", title: "persistence mechanism in artifact", needles: &["crontab", "systemd", "run key", "schtasks"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[88, 389, 445, 636, 3268, 5985, 9389],
    device: &[],
};

/// All `ad` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ad-aclpath", &ACLPATH),
    ("ad-asreproast", &ASREPROAST),
    ("ad-atexec", &ATEXEC),
    ("ad-bloodhound", &BLOODHOUND),
    ("ad-cert-req", &CERT_REQ),
    ("ad-credhunt-local", &CREDHUNT_LOCAL),
    ("ad-dcom-exec", &DCOM_EXEC),
    ("ad-dcsync-audit", &DCSYNC_AUDIT),
    ("ad-delegation-abuse", &DELEGATION_ABUSE),
    ("ad-dllhijack", &DLLHIJACK),
    ("ad-esc-scan", &ESC_SCAN),
    ("ad-exchange-spray", &EXCHANGE_SPRAY),
    ("ad-gpoaudit", &GPOAUDIT),
    ("ad-groupmine", &GROUPMINE),
    ("ad-kerb-brute", &KERB_BRUTE),
    ("ad-kerb-policy", &KERB_POLICY),
    ("ad-kerberoast", &KERBEROAST),
    ("ad-kerbevent", &KERBEVENT),
    ("ad-ntlmrelay-adcs", &NTLMRELAY_ADCS),
    ("ad-passthehash", &PASSTHEHASH),
    ("ad-patchgap", &PATCHGAP),
    ("ad-pkinit-audit", &PKINIT_AUDIT),
    ("ad-preauth-scan", &PREAUTH_SCAN),
    ("ad-registry-audit", &REGISTRY_AUDIT),
    ("ad-sccm-abuse-lab", &SCCM_ABUSE_LAB),
    ("ad-smbrelay-audit", &SMBRELAY_AUDIT),
    ("ad-svc-abuse", &SVC_ABUSE),
    ("ad-tgt-forge-audit", &TGT_FORGE_AUDIT),
    ("ad-ticketmgr", &TICKETMGR),
    ("ad-token-audit", &TOKEN_AUDIT),
    ("ad-userenum", &USERENUM),
    ("ad-winprivesc", &WINPRIVESC),
    ("ad-wmi-persist-audit", &WMI_PERSIST_AUDIT),
];
