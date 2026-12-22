//! Generated specx specs for CAT `wf` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `wf-badge-clone-lab` — badge cloning/emulation demonstration in authorized physical program
pub static BADGE_CLONE_LAB: Spec = Spec {
    tool: "wf-badge-clone-lab",
    subject: "badge cloning/emulation demonstration in authorized physical program",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-discover` — BLE discovery: advertisers, services, characteristics
pub static BLE_DISCOVER: Spec = Spec {
    tool: "wf-ble-discover",
    subject: "BLE discovery: advertisers, services, characteristics",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-gatt` — GATT security: unauth reads/writes, notify spoof (authorized devices)
pub static BLE_GATT: Spec = Spec {
    tool: "wf-ble-gatt",
    subject: "GATT security: unauth reads/writes, notify spoof (authorized devices)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-mesh` — BLE mesh network analysis: provisioning security, node inventory
pub static BLE_MESH: Spec = Spec {
    tool: "wf-ble-mesh",
    subject: "BLE mesh network analysis: provisioning security, node inventory",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-mitm-lab` — BLE MITM/replay validation on owned devices (lab)
pub static BLE_MITM_LAB: Spec = Spec {
    tool: "wf-ble-mitm-lab",
    subject: "BLE MITM/replay validation on owned devices (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-pair-audit` — BLE pairing/bonding strength: JustWorks/Passkey/OOB, KNOB feasibility
pub static BLE_PAIR_AUDIT: Spec = Spec {
    tool: "wf-ble-pair-audit",
    subject: "BLE pairing/bonding strength: JustWorks/Passkey/OOB, KNOB feasibility",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ble-track` — BLE tracker misuse detection (AirTag-class stalking detection for facilities)
pub static BLE_TRACK: Spec = Spec {
    tool: "wf-ble-track",
    subject: "BLE tracker misuse detection (AirTag-class stalking detection for facilities)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-bt-discover` — BT Classic discovery: devices, names, classes, services (SDP)
pub static BT_DISCOVER: Spec = Spec {
    tool: "wf-bt-discover",
    subject: "BT Classic discovery: devices, names, classes, services (SDP)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-bt-vuln` — BT vulnerability scanner: BlueBorne/BrakTooth/BlueFrag-class checks (safe)
pub static BT_VULN: Spec = Spec {
    tool: "wf-bt-vuln",
    subject: "BT vulnerability scanner: BlueBorne/BrakTooth/BlueFrag-class checks (safe)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-channel-map` — spectrum/co-channel interference map for coverage+rogue analysis
pub static CHANNEL_MAP: Spec = Spec {
    tool: "wf-channel-map",
    subject: "spectrum/co-channel interference map for coverage+rogue analysis",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-desfire-audit` — DESFire/Plus posture: app/key structure, version
pub static DESFIRE_AUDIT: Spec = Spec {
    tool: "wf-desfire-audit",
    subject: "DESFire/Plus posture: app/key structure, version",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
        Check { key: "rfid-marker", sev: "medium", title: "RFID/NFC artifact content detected", needles: &["uid", "mifare", "ndef", "atqa", "sak"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-discover` — WiFi discovery: APs, clients, channels, encryption posture
pub static DISCOVER: Spec = Spec {
    tool: "wf-discover",
    subject: "WiFi discovery: APs, clients, channels, encryption posture",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
        Check { key: "wireless", sev: "medium", title: "wireless credential / config in artifact", needles: &["ssid", "wpa", "psk", "wlan"] },
        Check { key: "crack-target", sev: "medium", title: "crackable artifact in artifact", needles: &["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-drift-mon` — continuous authorized monitor: new APs/clients/ssids vs baseline
pub static DRIFT_MON: Spec = Spec {
    tool: "wf-drift-mon",
    subject: "continuous authorized monitor: new APs/clients/ssids vs baseline",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-eap-audit` — WPA-Enterprise audit: EAP methods, cert validation on clients, RADIUS posture
pub static EAP_AUDIT: Spec = Spec {
    tool: "wf-eap-audit",
    subject: "WPA-Enterprise audit: EAP methods, cert validation on clients, RADIUS posture",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "adcs-template", sev: "high", title: "certificate-template ESC condition", needles: &["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-evil-twin-lab` — rogue-AP / captive-portal simulation in lab for awareness testing (consent program)
pub static EVIL_TWIN_LAB: Spec = Spec {
    tool: "wf-evil-twin-lab",
    subject: "rogue-AP / captive-portal simulation in lab for awareness testing (consent program)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-handshake-cap` — WPA handshake capture (passive + deauth-limited to own APs/clients)
pub static HANDSHAKE_CAP: Spec = Spec {
    tool: "wf-handshake-cap",
    subject: "WPA handshake capture (passive + deauth-limited to own APs/clients)",
    parser: Parser::Pcap,
    artifact_arg: "pcap",
    hint: "--pcap <path> | --target <host>",
    checks: &[
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "!eapol", sev: "info", title: "no EAPOL/handshake frames in the capture", needles: &["0x888e", "eapol", "pmkid"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-hidden-ssid` — hidden-SSID discovery + client-probe leakage mapping
pub static HIDDEN_SSID: Spec = Spec {
    tool: "wf-hidden-ssid",
    subject: "hidden-SSID discovery + client-probe leakage mapping",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-ism-decode` — ISM protocol decode: weather stations, sensors, keyfobs (passive decode, lab)
pub static ISM_DECODE: Spec = Spec {
    tool: "wf-ism-decode",
    subject: "ISM protocol decode: weather stations, sensors, keyfobs (passive decode, lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-krack-class` — KRACK/KR00K/dragonslayer-class vulnerability detection (safe probes)
pub static KRACK_CLASS: Spec = Spec {
    tool: "wf-krack-class",
    subject: "KRACK/KR00K/dragonslayer-class vulnerability detection (safe probes)",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "!eapol", sev: "info", title: "no EAPOL/handshake frames in the capture", needles: &["0x888e", "eapol", "pmkid"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-mifare-audit` — Mifare Classic security: default keys, nested/hardnested feasibility (owned cards)
pub static MIFARE_AUDIT: Spec = Spec {
    tool: "wf-mifare-audit",
    subject: "Mifare Classic security: default keys, nested/hardnested feasibility (owned cards)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-nfc-data` — NFC data parsing: NDEF records, payment-meta (non-PAN), access payloads
pub static NFC_DATA: Spec = Spec {
    tool: "wf-nfc-data",
    subject: "NFC data parsing: NDEF records, payment-meta (non-PAN), access payloads",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "rfid-marker", sev: "medium", title: "RFID/NFC artifact content detected", needles: &["uid", "mifare", "ndef", "atqa", "sak"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-pinfish` — PNL (preferred network list) leakage: client probe history → spoof targets (authorized awareness)
pub static PINFISH: Spec = Spec {
    tool: "wf-pinfish",
    subject: "PNL (preferred network list) leakage: client probe history → spoof targets (authorized awareness)",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "user-history", sev: "medium", title: "user activity history in artifact", needles: &["history", "recent", "recentdocs", "psreadline"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-pmkid` — PMKID clientless attack on authorized APs
pub static PMKID: Spec = Spec {
    tool: "wf-pmkid",
    subject: "PMKID clientless attack on authorized APs",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "!eapol", sev: "info", title: "no EAPOL/handshake frames in the capture", needles: &["0x888e", "eapol", "pmkid"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-pocsag-flex` — pager protocol decode (passive, authorized facilities assessment)
pub static POCSAG_FLEX: Spec = Spec {
    tool: "wf-pocsag-flex",
    subject: "pager protocol decode (passive, authorized facilities assessment)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-replay-lab` — RF replay-attack validation on owned receivers (garage/gate-class in lab)
pub static REPLAY_LAB: Spec = Spec {
    tool: "wf-replay-lab",
    subject: "RF replay-attack validation on owned receivers (garage/gate-class in lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "java-meta", sev: "low", title: "Java/DEX metadata in artifact", needles: &["dex\\n", "classes.dex", "java/lang"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-rfid-discover` — RFID/NFC card discovery + UID/type census (reader hardware via HAL)
pub static RFID_DISCOVER: Spec = Spec {
    tool: "wf-rfid-discover",
    subject: "RFID/NFC card discovery + UID/type census (reader hardware via HAL)",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "rfid-marker", sev: "medium", title: "RFID/NFC artifact content detected", needles: &["uid", "mifare", "ndef", "atqa", "sak"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-roaming-audit` — 802.11r/k/v roaming security review
pub static ROAMING_AUDIT: Spec = Spec {
    tool: "wf-roaming-audit",
    subject: "802.11r/k/v roaming security review",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "wireless", sev: "medium", title: "wireless credential / config in artifact", needles: &["ssid", "wpa", "psk", "wlan"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-sdr-scan` — spectrum survey + signal census (ISM bands common IoT)
pub static SDR_SCAN: Spec = Spec {
    tool: "wf-sdr-scan",
    subject: "spectrum survey + signal census (ISM bands common IoT)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-tpms-audit` — TPMS/sensor RF leakage review (facility vehicles/industrial)
pub static TPMS_AUDIT: Spec = Spec {
    tool: "wf-tpms-audit",
    subject: "TPMS/sensor RF leakage review (facility vehicles/industrial)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "rf-marker", sev: "low", title: "RF/ISM artifact content detected", needles: &["ndf", "pocsag", "flex", "tpms"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// `wf-wps-audit` — WPS posture: PIN/ Pixie-dust feasibility (authorized APs)
pub static WPS_AUDIT: Spec = Spec {
    tool: "wf-wps-audit",
    subject: "WPS posture: PIN/ Pixie-dust feasibility (authorized APs)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "wifi-marker", sev: "medium", title: "802.11 artifact content detected", needles: &["0x0800", "beacon", "eapol", "802.11", "probe"] },
        Check { key: "!eapol", sev: "info", title: "no EAPOL/handshake frames in the capture", needles: &["0x888e", "eapol", "pmkid"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
};

/// All `wf` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("wf-badge-clone-lab", &BADGE_CLONE_LAB),
    ("wf-ble-discover", &BLE_DISCOVER),
    ("wf-ble-gatt", &BLE_GATT),
    ("wf-ble-mesh", &BLE_MESH),
    ("wf-ble-mitm-lab", &BLE_MITM_LAB),
    ("wf-ble-pair-audit", &BLE_PAIR_AUDIT),
    ("wf-ble-track", &BLE_TRACK),
    ("wf-bt-discover", &BT_DISCOVER),
    ("wf-bt-vuln", &BT_VULN),
    ("wf-channel-map", &CHANNEL_MAP),
    ("wf-desfire-audit", &DESFIRE_AUDIT),
    ("wf-discover", &DISCOVER),
    ("wf-drift-mon", &DRIFT_MON),
    ("wf-eap-audit", &EAP_AUDIT),
    ("wf-evil-twin-lab", &EVIL_TWIN_LAB),
    ("wf-handshake-cap", &HANDSHAKE_CAP),
    ("wf-hidden-ssid", &HIDDEN_SSID),
    ("wf-ism-decode", &ISM_DECODE),
    ("wf-krack-class", &KRACK_CLASS),
    ("wf-mifare-audit", &MIFARE_AUDIT),
    ("wf-nfc-data", &NFC_DATA),
    ("wf-pinfish", &PINFISH),
    ("wf-pmkid", &PMKID),
    ("wf-pocsag-flex", &POCSAG_FLEX),
    ("wf-replay-lab", &REPLAY_LAB),
    ("wf-rfid-discover", &RFID_DISCOVER),
    ("wf-roaming-audit", &ROAMING_AUDIT),
    ("wf-sdr-scan", &SDR_SCAN),
    ("wf-tpms-audit", &TPMS_AUDIT),
    ("wf-wps-audit", &WPS_AUDIT),
];
