//! Generated specx specs for CAT `ot` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `ot-fw-crypto` — firmware crypto review: hardcoded keys, weak TLS configs, key formats
pub static FW_CRYPTO: Spec = Spec {
    tool: "ot-fw-crypto",
    subject: "firmware crypto review: hardcoded keys, weak TLS configs, key formats",
    parser: Parser::Binary,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-diff` — firmware version diffing: patch analysis, silent-fix detection
pub static FW_DIFF: Spec = Spec {
    tool: "ot-fw-diff",
    subject: "firmware version diffing: patch analysis, silent-fix detection",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "patch-gap", sev: "medium", title: "missing security update evidence", needles: &["missing", "kb", "not installed"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-emulate` — user-mode emulation for dynamic probing (lab)
pub static FW_EMULATE: Spec = Spec {
    tool: "ot-fw-emulate",
    subject: "user-mode emulation for dynamic probing (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "instrumentation", sev: "medium", title: "instrumentation hook surface", needles: &["frida", "interceptor", "attach", "hook"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-extract` — firmware extraction: filesystems, kernels, bootloaders from images
pub static FW_EXTRACT: Spec = Spec {
    tool: "ot-fw-extract",
    subject: "firmware extraction: filesystems, kernels, bootloaders from images",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "fw-filesystem", sev: "low", title: "firmware filesystem in artifact", needles: &["hsqs", "squashfs", "jffs2", "binwalk"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-report` — firmware risk scorecard: aggregate static findings → executive summary
pub static FW_REPORT: Spec = Spec {
    tool: "ot-fw-report",
    subject: "firmware risk scorecard: aggregate static findings → executive summary",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-sbom` — firmware SBOM: component/version identification across binaries
pub static FW_SBOM: Spec = Spec {
    tool: "ot-fw-sbom",
    subject: "firmware SBOM: component/version identification across binaries",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "vuln-dependency", sev: "medium", title: "known-vulnerable dependency", needles: &["cve-", "high", "critical"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-fw-static` — extracted-rootfs audit: binaries, configs, init scripts, creds
pub static FW_STATIC: Spec = Spec {
    tool: "ot-fw-static",
    subject: "extracted-rootfs audit: binaries, configs, init scripts, creds",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-glitch-lab` — fault-injection feasibility review (voltage/clock, research-lab only)
pub static GLITCH_LAB: Spec = Spec {
    tool: "ot-glitch-lab",
    subject: "fault-injection feasibility review (voltage/clock, research-lab only)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "malware-indicator", sev: "high", title: "malware indicator in artifact", needles: &["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-homekit-matter` — HomeKit/Matter controller security review (lab)
pub static HOMEKIT_MATTER: Spec = Spec {
    tool: "ot-homekit-matter",
    subject: "HomeKit/Matter controller security review (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-ics-passive` — passive ICS network mapping from captures: protocols, roles, commands seen
pub static ICS_PASSIVE: Spec = Spec {
    tool: "ot-ics-passive",
    subject: "passive ICS network mapping from captures: protocols, roles, commands seen",
    parser: Parser::Pcap,
    artifact_arg: "pcap",
    hint: "--pcap <path> | --target <host>",
    checks: &[
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-iot-defaults` — IoT default-credential engine (roster id; was ot-idefaults)
pub static IDEFAULTS: Spec = Spec {
    tool: "ot-iot-defaults",
    subject: "ot-iot-defaults",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "backdoor", sev: "high", title: "vendor backdoor / default credential", needles: &["backdoor", "admin:admin", "default password", "telnetd"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-jtag-scan` — JTAG/SWD chain discovery (lab hardware via HAL adapters)
pub static JTAG_SCAN: Spec = Spec {
    tool: "ot-jtag-scan",
    subject: "JTAG/SWD chain discovery (lab hardware via HAL adapters)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-lora-audit` — LoRaWAN review: join procedures, key management (deployment audit)
pub static LORA_AUDIT: Spec = Spec {
    tool: "ot-lora-audit",
    subject: "LoRaWAN review: join procedures, key management (deployment audit)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-mqtt-fuzz` — MQTT protocol fuzzer (broker robustness, lab)
pub static MQTT_FUZZ: Spec = Spec {
    tool: "ot-mqtt-fuzz",
    subject: "MQTT protocol fuzzer (broker robustness, lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-rtos-analyze` — RTOS firmware (VxWorks/FreeRTOS/Zephyr) analysis: tasks, symbols, config
pub static RTOS_ANALYZE: Spec = Spec {
    tool: "ot-rtos-analyze",
    subject: "RTOS firmware (VxWorks/FreeRTOS/Zephyr) analysis: tasks, symbols, config",
    parser: Parser::Binary,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-sidechannel-lab` — power-analysis feasibility (research-lab, owned devices)
pub static SIDECHANNEL_LAB: Spec = Spec {
    tool: "ot-sidechannel-lab",
    subject: "power-analysis feasibility (research-lab, owned devices)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-spi-i2c-dump` — SPI/I2C flash dumping (owned devices, lab)
pub static SPI_I2C_DUMP: Spec = Spec {
    tool: "ot-spi-i2c-dump",
    subject: "SPI/I2C flash dumping (owned devices, lab)",
    parser: Parser::Text,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-uart-finder` — UART/console discovery documentation: baud detection, console-access review (lab boards)
pub static UART_FINDER: Spec = Spec {
    tool: "ot-uart-finder",
    subject: "UART/console discovery documentation: baud detection, console-access review (lab boards)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-uboot-audit` — U-Boot bootloader review (roster id; was ot-uboaudit)
pub static UBOAUDIT: Spec = Spec {
    tool: "ot-uboot-audit",
    subject: "ot-uboot-audit",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-vendor-backdoor` — vendor backdoor patterns: magic-packet services, debug daemons
pub static VENDOR_BACKDOOR: Spec = Spec {
    tool: "ot-vendor-backdoor",
    subject: "vendor backdoor patterns: magic-packet services, debug daemons",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "debug-surface", sev: "medium", title: "debug/attach surface present", needles: &["debugger", "breakpoint", "attach"] },
        Check { key: "backdoor", sev: "high", title: "vendor backdoor / default credential", needles: &["backdoor", "admin:admin", "default password", "telnetd"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-zigbee-audit` — Zigbee security: network discovery, key transport review (lab sniffer)
pub static ZIGBEE_AUDIT: Spec = Spec {
    tool: "ot-zigbee-audit",
    subject: "Zigbee security: network discovery, key transport review (lab sniffer)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// `ot-zwave-audit` — Z-Wave posture: S0/S2 usage, inclusion security (lab)
pub static ZWAVE_AUDIT: Spec = Spec {
    tool: "ot-zwave-audit",
    subject: "Z-Wave posture: S0/S2 usage, inclusion security (lab)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "artifact-marker", sev: "low", title: "artifact carries content relevant to the tool subject", needles: &["error", "warning", "success", "true"] },
    ],
    ports: &[1883, 502, 47808, 8883, 5683],
    device: &["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
};

/// All `ot` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("ot-fw-crypto", &FW_CRYPTO),
    ("ot-fw-diff", &FW_DIFF),
    ("ot-fw-emulate", &FW_EMULATE),
    ("ot-fw-extract", &FW_EXTRACT),
    ("ot-fw-report", &FW_REPORT),
    ("ot-fw-sbom", &FW_SBOM),
    ("ot-fw-static", &FW_STATIC),
    ("ot-glitch-lab", &GLITCH_LAB),
    ("ot-homekit-matter", &HOMEKIT_MATTER),
    ("ot-ics-passive", &ICS_PASSIVE),
    ("ot-idefaults", &IDEFAULTS),
    ("ot-jtag-scan", &JTAG_SCAN),
    ("ot-lora-audit", &LORA_AUDIT),
    ("ot-mqtt-fuzz", &MQTT_FUZZ),
    ("ot-rtos-analyze", &RTOS_ANALYZE),
    ("ot-sidechannel-lab", &SIDECHANNEL_LAB),
    ("ot-spi-i2c-dump", &SPI_I2C_DUMP),
    ("ot-uart-finder", &UART_FINDER),
    ("ot-uboaudit", &UBOAUDIT),
    ("ot-vendor-backdoor", &VENDOR_BACKDOOR),
    ("ot-zigbee-audit", &ZIGBEE_AUDIT),
    ("ot-zwave-audit", &ZWAVE_AUDIT),
];
