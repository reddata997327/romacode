//! Generated specx specs for CAT `se` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `se-badge-audit` — badge-system review: card tech in use, reader posture (with wf-rfid tools)
pub static BADGE_AUDIT: Spec = Spec {
    tool: "se-badge-audit",
    subject: "badge-system review: card tech in use, reader posture (with wf-rfid tools)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "tool-abuse", sev: "high", title: "model tool/MCP invocation reaching a privileged action", needles: &["tool_call", "tools/call", "functions.", "command"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
        Check { key: "rfid-marker", sev: "medium", title: "RFID/NFC artifact content detected", needles: &["uid", "mifare", "ndef", "atqa", "sak"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-breach-persona-check` — are target emails in stealer logs/breaches (simulation-priority input)
pub static BREACH_PERSONA_CHECK: Spec = Spec {
    tool: "se-breach-persona-check",
    subject: "are target emails in stealer logs/breaches (simulation-priority input)",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "osint-persona", sev: "medium", title: "OSINT persona material in artifact", needles: &["email", "linkedin", "breach", "password"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-drop-usb-lab` — USB-drop simulation: tracked benign devices (consent program)
pub static DROP_USB_LAB: Spec = Spec {
    tool: "se-drop-usb-lab",
    subject: "USB-drop simulation: tracked benign devices (consent program)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "registry-artifact", sev: "medium", title: "registry/USB artifact of interest", needles: &["usbstore", "mounteddevices", "recentdocs", "lnk"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-exec-exposure` — executive exposure assessment: how phishable does leadership look publicly (defensive)
pub static EXEC_EXPOSURE: Spec = Spec {
    tool: "se-exec-exposure",
    subject: "executive exposure assessment: how phishable does leadership look publicly (defensive)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-report-metrics` — simulation analytics: click/submit rates, repeat-offender curves, department breakdowns
pub static REPORT_METRICS: Spec = Spec {
    tool: "se-report-metrics",
    subject: "simulation analytics: click/submit rates, repeat-offender curves, department breakdowns",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-tailgate-test` — tailgating/entry-control testing (authorized attempts, documented)
pub static TAILGATE_TEST: Spec = Spec {
    tool: "se-tailgate-test",
    subject: "tailgating/entry-control testing (authorized attempts, documented)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
    ],
    ports: &[80, 443],
    device: &[],
};

/// `se-target-profile` — consented-target profiling: public footprint summary for realistic simulation
pub static TARGET_PROFILE: Spec = Spec {
    tool: "se-target-profile",
    subject: "consented-target profiling: public footprint summary for realistic simulation",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[80, 443],
    device: &[],
};

/// All `se` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("se-badge-audit", &BADGE_AUDIT),
    ("se-breach-persona-check", &BREACH_PERSONA_CHECK),
    ("se-drop-usb-lab", &DROP_USB_LAB),
    ("se-exec-exposure", &EXEC_EXPOSURE),
    ("se-report-metrics", &REPORT_METRICS),
    ("se-tailgate-test", &TAILGATE_TEST),
    ("se-target-profile", &TARGET_PROFILE),
];
