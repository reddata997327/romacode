//! Generated specx specs for CAT `fx` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `fx-antiforensics-detect` — anti-forensic indicator scan: timestomp, wiping tools, log tampering
pub static ANTIFORENSICS_DETECT: Spec = Spec {
    tool: "fx-antiforensics-detect",
    subject: "anti-forensic indicator scan: timestomp, wiping tools, log tampering",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-apfs-parse` — APFS container/volume analysis: snapshots, sealed volumes
pub static APFS_PARSE: Spec = Spec {
    tool: "fx-apfs-parse",
    subject: "APFS container/volume analysis: snapshots, sealed volumes",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "filesystem-artifact", sev: "medium", title: "filesystem records in artifact", needles: &["mft", "inode", "ext4", "apfs", "ntfs"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-auditd-hunt` — Linux auditd/execve analysis: command reconstruction, user attribution
pub static AUDITD_HUNT: Spec = Spec {
    tool: "fx-auditd-hunt",
    subject: "Linux auditd/execve analysis: command reconstruction, user attribution",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-auth-log-analyze` — authentication log analysis: brute force, spraying, impossible travel
pub static AUTH_LOG_ANALYZE: Spec = Spec {
    tool: "fx-auth-log-analyze",
    subject: "authentication log analysis: brute force, spraying, impossible travel",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "lockout-policy", sev: "medium", title: "account lockout threshold visible", needles: &["lockoutthreshold", "lockout", "badpwdcount"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "spray", sev: "medium", title: "spray target list in artifact", needles: &["users", "password", "spray"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-browser-forensics` — browser artifacts: history, downloads, cookies, cache (Chrome/FF/Edge)
pub static BROWSER_FORENSICS: Spec = Spec {
    tool: "fx-browser-forensics",
    subject: "browser artifacts: history, downloads, cookies, cache (Chrome/FF/Edge)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
        Check { key: "user-history", sev: "medium", title: "user activity history in artifact", needles: &["history", "recent", "recentdocs", "psreadline"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-carve-files` — file carving from raw images/memory: documents, images, archives
pub static CARVE_FILES: Spec = Spec {
    tool: "fx-carve-files",
    subject: "file carving from raw images/memory: documents, images, archives",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-cloudlog-hunt` — cloud trail analysis: CloudTrail/Azure Activity/GCP audit anomalies
pub static CLOUDLOG_HUNT: Spec = Spec {
    tool: "fx-cloudlog-hunt",
    subject: "cloud trail analysis: CloudTrail/Azure Activity/GCP audit anomalies",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "app-secret", sev: "high", title: "application secret/certificate in artifact", needles: &["client_secret", "tenant", "serviceprincipal"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-crash-analyze` — crash-dump analysis (BSOD/panic): fault context, driver blame
pub static CRASH_ANALYZE: Spec = Spec {
    tool: "fx-crash-analyze",
    subject: "crash-dump analysis (BSOD/panic): fault context, driver blame",
    parser: Parser::Binary,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-email-forensics` — mailbox analysis: PST/OST/mbox/eml, headers, attachments
pub static EMAIL_FORENSICS: Spec = Spec {
    tool: "fx-email-forensics",
    subject: "mailbox analysis: PST/OST/mbox/eml, headers, attachments",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-evtx-hunt` — EVTX hunting: suspicious-event rules, Sigma-on-EVTX
pub static EVTX_HUNT: Spec = Spec {
    tool: "fx-evtx-hunt",
    subject: "EVTX hunting: suspicious-event rules, Sigma-on-EVTX",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-ext-journal` — ext3/4 journal analysis: recover prior states, deleted inodes
pub static EXT_JOURNAL: Spec = Spec {
    tool: "fx-ext-journal",
    subject: "ext3/4 journal analysis: recover prior states, deleted inodes",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
        Check { key: "filesystem-artifact", sev: "medium", title: "filesystem records in artifact", needles: &["mft", "inode", "ext4", "apfs", "ntfs"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-fs-walk` — filesystem analysis of images/devices: NTFS/ext4/APFS metadata, deleted entries
pub static FS_WALK: Spec = Spec {
    tool: "fx-fs-walk",
    subject: "filesystem analysis of images/devices: NTFS/ext4/APFS metadata, deleted entries",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "filesystem-artifact", sev: "medium", title: "filesystem records in artifact", needles: &["mft", "inode", "ext4", "apfs", "ntfs"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-image-mount` — forensic image handling: E01/RAW/AFF4 read, verify hashes
pub static IMAGE_MOUNT: Spec = Spec {
    tool: "fx-image-mount",
    subject: "forensic image handling: E01/RAW/AFF4 read, verify hashes",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-linux-mem` — Linux memory analysis: tasks, modules, rootkit indicators
pub static LINUX_MEM: Spec = Spec {
    tool: "fx-linux-mem",
    subject: "Linux memory analysis: tasks, modules, rootkit indicators",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-lnk-jump` — Windows LNK/jumplist/prefetch/amcache analysis: execution + file-access proof
pub static LNK_JUMP: Spec = Spec {
    tool: "fx-lnk-jump",
    subject: "Windows LNK/jumplist/prefetch/amcache analysis: execution + file-access proof",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-log-parse` — multi-format log parser: Windows EVTX, syslog, auditd, IIS/apache/nginx, cloud logs
pub static LOG_PARSE: Spec = Spec {
    tool: "fx-log-parse",
    subject: "multi-format log parser: Windows EVTX, syslog, auditd, IIS/apache/nginx, cloud logs",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mem-creds` — credential material in memory: hashes, keys, tokens (lawful images)
pub static MEM_CREDS: Spec = Spec {
    tool: "fx-mem-creds",
    subject: "credential material in memory: hashes, keys, tokens (lawful images)",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mem-inject` — code-injection/hollowing detection in memory
pub static MEM_INJECT: Spec = Spec {
    tool: "fx-mem-inject",
    subject: "code-injection/hollowing detection in memory",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mem-malware-hunt` — memory-resident malware hunting: YARA on memory, anomaly scoring
pub static MEM_MALWARE_HUNT: Spec = Spec {
    tool: "fx-mem-malware-hunt",
    subject: "memory-resident malware hunting: YARA on memory, anomaly scoring",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "yara-match", sev: "high", title: "signature match in artifact", needles: &["rule ", "matched", "yara"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mem-net` — network artifacts from memory: connections, sockets, DNS cache
pub static MEM_NET: Spec = Spec {
    tool: "fx-mem-net",
    subject: "network artifacts from memory: connections, sockets, DNS cache",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mem-parse` — memory image framework: Windows/Linux profile handling, process lists
pub static MEM_PARSE: Spec = Spec {
    tool: "fx-mem-parse",
    subject: "memory image framework: Windows/Linux profile handling, process lists",
    parser: Parser::Binary,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "osint-persona", sev: "medium", title: "OSINT persona material in artifact", needles: &["email", "linkedin", "breach", "password"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mft-parse` — NTFS $MFT deep parse: records, $UsnJrnl, $LogFile
pub static MFT_PARSE: Spec = Spec {
    tool: "fx-mft-parse",
    subject: "NTFS $MFT deep parse: records, $UsnJrnl, $LogFile",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "filesystem-artifact", sev: "medium", title: "filesystem records in artifact", needles: &["mft", "inode", "ext4", "apfs", "ntfs"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-mobile-backup` — mobile backup/UFED-style extraction analysis (iTunes backup, ADB backup)
pub static MOBILE_BACKUP: Spec = Spec {
    tool: "fx-mobile-backup",
    subject: "mobile backup/UFED-style extraction analysis (iTunes backup, ADB backup)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-part-recover` — partition/RAID recovery analysis: damaged tables, mdadm/LVM
pub static PART_RECOVER: Spec = Spec {
    tool: "fx-part-recover",
    subject: "partition/RAID recovery analysis: damaged tables, mdadm/LVM",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "filesystem-artifact", sev: "medium", title: "filesystem records in artifact", needles: &["mft", "inode", "ext4", "apfs", "ntfs"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-registry-hive` — registry hive analysis: run keys, services, USB, user activity
pub static REGISTRY_HIVE: Spec = Spec {
    tool: "fx-registry-hive",
    subject: "registry hive analysis: run keys, services, USB, user activity",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-shadow-copy` — VSS/Shadow-copy mining: diff extraction, previous versions
pub static SHADOW_COPY: Spec = Spec {
    tool: "fx-shadow-copy",
    subject: "VSS/Shadow-copy mining: diff extraction, previous versions",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "anti-forensics", sev: "medium", title: "anti-forensic / log-tampering indicator", needles: &["deleted", "zeroed", "vssadmin", "cleared"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
        Check { key: "user-history", sev: "medium", title: "user activity history in artifact", needles: &["history", "recent", "recentdocs", "psreadline"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-swap-hiber` — pagefile/hiberfil/swap analysis: memory remnants, credentials-in-page
pub static SWAP_HIBER: Spec = Spec {
    tool: "fx-swap-hiber",
    subject: "pagefile/hiberfil/swap analysis: memory remnants, credentials-in-page",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-timeline` — super-timeline builder: fs + logs + registry + memory into one chronology
pub static TIMELINE: Spec = Spec {
    tool: "fx-timeline",
    subject: "super-timeline builder: fs + logs + registry + memory into one chronology",
    parser: Parser::Binary,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
        Check { key: "memory-artifact", sev: "high", title: "memory image content of interest", needles: &["lsass", "pagefile", "hiberfil", "process list"] },
        Check { key: "timeline-entry", sev: "low", title: "timeline entries extracted", needles: &["timestamp", "2020-", "2021-", "2024-"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-usb-history` — USB/device-history reconstruction (Windows registry + Linux logs)
pub static USB_HISTORY: Spec = Spec {
    tool: "fx-usb-history",
    subject: "USB/device-history reconstruction (Windows registry + Linux logs)",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "registry-autorun", sev: "medium", title: "registry autorun / policy key in artifact", needles: &["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
        Check { key: "user-history", sev: "medium", title: "user activity history in artifact", needles: &["history", "recent", "recentdocs", "psreadline"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// `fx-weblog-attack` — web access-log attack reconstruction: scan patterns, exploit attempts, data staging
pub static WEBLOG_ATTACK: Spec = Spec {
    tool: "fx-weblog-attack",
    subject: "web access-log attack reconstruction: scan patterns, exploit attempts, data staging",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "web-attack", sev: "high", title: "web attack trace in log artifact", needles: &["union select", "../", "<script", "select * from"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[80, 443],
    device: &["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
};

/// All `fx` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("fx-antiforensics-detect", &ANTIFORENSICS_DETECT),
    ("fx-apfs-parse", &APFS_PARSE),
    ("fx-auditd-hunt", &AUDITD_HUNT),
    ("fx-auth-log-analyze", &AUTH_LOG_ANALYZE),
    ("fx-browser-forensics", &BROWSER_FORENSICS),
    ("fx-carve-files", &CARVE_FILES),
    ("fx-cloudlog-hunt", &CLOUDLOG_HUNT),
    ("fx-crash-analyze", &CRASH_ANALYZE),
    ("fx-email-forensics", &EMAIL_FORENSICS),
    ("fx-evtx-hunt", &EVTX_HUNT),
    ("fx-ext-journal", &EXT_JOURNAL),
    ("fx-fs-walk", &FS_WALK),
    ("fx-image-mount", &IMAGE_MOUNT),
    ("fx-linux-mem", &LINUX_MEM),
    ("fx-lnk-jump", &LNK_JUMP),
    ("fx-log-parse", &LOG_PARSE),
    ("fx-mem-creds", &MEM_CREDS),
    ("fx-mem-inject", &MEM_INJECT),
    ("fx-mem-malware-hunt", &MEM_MALWARE_HUNT),
    ("fx-mem-net", &MEM_NET),
    ("fx-mem-parse", &MEM_PARSE),
    ("fx-mft-parse", &MFT_PARSE),
    ("fx-mobile-backup", &MOBILE_BACKUP),
    ("fx-part-recover", &PART_RECOVER),
    ("fx-registry-hive", &REGISTRY_HIVE),
    ("fx-shadow-copy", &SHADOW_COPY),
    ("fx-swap-hiber", &SWAP_HIBER),
    ("fx-timeline", &TIMELINE),
    ("fx-usb-history", &USB_HISTORY),
    ("fx-weblog-attack", &WEBLOG_ATTACK),
];
