#!/usr/bin/env python3
"""Generate `specs_<cat>.rs` for every rtools category crate.

Each tool that was a templated stub (plan-only / directory-walk scanner) gets a
real `rtools_core::specx::Spec`: which argument carries the artifact, how to
parse it, which signature checks decide a finding, which TCP ports are probed
when a live target is given, and which local device nodes prove readiness.
The checks are derived from the tool's own roster purpose.
"""

import json
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# ---------------------------------------------------------------- check catalog
# (regex over "purpose (≈ classic)", key, sev, title, needles)
CATALOG = [
    (r"\bldap", "ldap-bind", "medium", "LDAP traffic present in artifact (bind/base-dump exposure)", ["0x300c", "ldap", "dc="]),
    (r"bloodhound|sharphound", "bh-collector", "low", "BloodHound collector output in artifact", ["bloodhound", "sharphound", "meta.tag"]),
    (r"kerberoast|spn", "spn-records", "medium", "kerberoastable SPN records in artifact", ["servicename", "serviceprincipalname", "spn"]),
    (r"asrep|as-rep", "preauth-off", "high", "accounts with pre-authentication disabled", ["dontreqpreauth", "preauth", "as-rep"]),
    (r"\bacl\b|ace\b|writedacl|genericall", "acl-abuse", "high", "abusive ACL/ACE relationships in artifact", ["genericall", "writedacl", "genericwrite", "owns"]),
    (r"dcsync|drSUAPI|dcsync", "dcsync-right", "high", "DCSync-capable rights granted", ["ds-replication-get-changes", "replicating directory", "dcsync"]),
    (r"delegation", "delegation", "high", "unconstrained/constrained delegation configured", ["trustedfordelegation", "trusteetoauth", "unconstrained"]),
    (r"\bgpo\b", "gpo-policy", "medium", "GPO settings of interest in artifact", ["cpassword", "grouppolicy", "gpresult"]),
    (r"preauth|password.?spray|brute", "lockout-policy", "medium", "account lockout threshold visible", ["lockoutthreshold", "lockout", "badpwdcount"]),
    (r"ntlm.?relay|relay", "smb-signing-off", "high", "SMB signing not required (relay path open)", ["!requiresecuritysignature", "signing:false", "smbsigningdisabled"]),
    (r"adcs|cert|esc\d", "adcs-template", "high", "certificate-template ESC condition", ["enrollable", "enrolleesuppliesubject", "esc1", "clientauth"]),
    (r"pkinit", "pkinit-mapping", "medium", "PKINIT / altSecID mapping present", ["pkinit", "altscid", "kdc_eku"]),
    (r"tgt|ticket", "ticket-material", "high", "Kerberos ticket material found in artifact", ["krbtgt", "ticket.kirbi", "0x6082", "tgt"]),
    (r"token|impersonat|privilege", "privileged-token", "high", "privileged token / impersonation handles", ["seimpersonate", "seassignprimarytoken", "debug privilege"]),
    (r"winprivesc|privesc|unquoted|service", "privesc-path", "high", "local privilege-escalation indicator", ["autopath", "unquoted", "alwaysinstallelevated", "maxsize"]),
    (r"registry|hive", "registry-autorun", "medium", "registry autorun / policy key in artifact", ["run\\\\", "currentversion\\\\run", "appinit_dlls", "winlogon"]),
    (r"smb|share", "smb-anon", "medium", "anonymous SMB/null-session exposure", ["ipc$", "null session", "anonymous logon"]),
    (r"patch|kb\d{5,}", "patch-gap", "medium", "missing security update evidence", ["missing", "kb", "not installed"]),
    (r"wmi|dcom|atexec|sccm", "remote-exec-path", "high", "remote-execution path in artifact", ["win32_process", "dcom", "atexec", "malicious"]),

    # ---- ai
    (r"prompt|indirect", "prompt-injection", "high", "prompt-injection marker in artifact", ["ignore previous", "system prompt", "disregard", "you are now"]),
    (r"rag|embedding|vector", "rag-poison", "high", "untrusted content entering retrieval context", ["retrieved", "embedding", "chunk", "vector"]),
    (r"mcp|tool", "tool-abuse", "high", "model tool/MCP invocation reaching a privileged action", ["tool_call", "tools/call", "functions.", "command"]),
    (r"exfil|leak", "exfil-channel", "high", "outbound channel that can carry model data", ["http://", "https://", "markdown image", "webhook"]),
    (r"sysleak|system prompt", "sysleak", "medium", "system-prompt text leaked into output", ["system prompt", "instructions", "you are chatgpt"]),
    (r"pii|privacy", "pii-exposure", "high", "personal data present in artifact", ["passport", "ssn", "date of birth", "national id"]),
    (r"token|secret|key", "secret-in-context", "high", "credential material inside model context", ["sk-", "ghp_", "bearer ", "api_key"]),

    # ---- blockchain
    (r"reentrancy|call", "reentrancy", "high", "external call before state update", ["call{value", ".call(", "delegatecall", "transfer("]),
    (r"access.?control|owner", "access-control", "high", "unguarded privileged function", ["onlyowner", "tx.origin", "require(msg.sender", "selfdestruct"]),
    (r"integer|overflow|round", "arithmetic", "medium", "unsafe arithmetic", ["unchecked", "block.timestamp", "mul(", "div("]),
    (r"oracle", "oracle-manip", "high", "price oracle read from a manipulable source", ["getreserves", "spot_price", "twap", "slot0"]),
    (r"approval|allowance|erc20", "token-approval", "medium", "unbounded token approval", ["approve(", "type(uint256).max", "permit("]),
    (r"signature|ecrecover|nonce", "sig-replay", "high", "signature check missing nonce/chain binding", ["ecrecover", "keccak256", "nonce"]),
    (r"proxy|upgrade|delegate", "proxy-upgrade", "medium", "upgradeable proxy storage risk", ["implementation", "upgrade", "initializer"]),
    (r"gas|grief", "gas-grief", "low", "gas-griefing loop", ["for (", "while (", "gasleft"]),
    (r"wallet|key|mnemonic", "key-material", "high", "wallet or key material in artifact", ["private key", "mnemonic", "xprv", "seed phrase"]),
    (r"contract|solidity|\.sol", "contract-source", "low", "solidity source present in artifact", ["pragma solidity", "contract ", "function "]),
    (r"reorg|finality", "reorg", "medium", "chain-reorg assumption", ["block.number", "confirmations", "reorg"]),

    # ---- cloud
    (r"s3|bucket|blob|storage", "public-storage", "high", "public / anonymous storage access", ["public-read", "allusers", "anonymous", "principal: \"*\""]),
    (r"iam|role|rbac|policy", "wildcard-permission", "high", "wildcard permission grant", ["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""]),
    (r"secret|key|credential", "secret-in-artifact", "high", "credential material in artifact", ["akia", "aws_secret_access_key", "client_secret", "private_key"]),
    (r"trail|logging|audit", "audit-gap", "medium", "audit/logging trail disabled or incomplete", ["logging: false", "enabled: false", "not configured", "cloudtrail"]),
    (r"k8s|kubernetes|kube|manifest|helm", "k8s-privileged", "high", "privileged / hostPath pod spec", ["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"]),
    (r"docker|container|image", "container-root", "high", "container runs as root / privileged", ["user root", "privileged", "latest", "security_opt"]),
    (r"terraform|cloudformation|cfn|tf\b", "iac-exposure", "high", "infrastructure-as-code exposure", ["0.0.0.0/0", "public", "\"\\*\"", "ignore_changes"]),
    (r"mfa|2fa", "mfa-gap", "high", "MFA not enforced", ["mfa: false", "disabled", "not enforced"]),
    (r"lambda|function", "function-env", "medium", "function environment variables in artifact", ["environment", "aws_lambda", "runtime"]),
    (r"pipeline|ci|workflow|github actions", "pipeline-inject", "high", "CI pipeline injection surface", ["pull_request_target", "curl | bash", "secrets.", "${{ github.event"]),
    (r"sbom|dependency|dep-", "vuln-dependency", "medium", "known-vulnerable dependency", ["cve-", "high", "critical"]),
    (r"eks|gke|aks|node", "node-privilege", "medium", "cluster node privilege surface", ["cluster-admin", "system:node", "kubelet"]),
    (r"entra|azure|app registration", "app-secret", "high", "application secret/certificate in artifact", ["client_secret", "tenant", "serviceprincipal"]),

    # ---- casino / cx
    (r"rng|random|prng", "weak-rng", "high", "predictable RNG state", ["math.random", "mt19937", "seed", "rand()"]),
    (r"jackpot|payout|pool", "jackpot-logic", "high", "jackpot/payout logic condition", ["jackpot", "payout", "contribution"]),
    (r"balance|cache", "balance-cache", "high", "balance read from cache (stale-state risk)", ["balance", "cache", "ttl", "redis"]),
    (r"race|concurren|double", "race-condition", "high", "non-atomic wager/credit sequence", ["lock", "transaction", "concurrent", "idempot"]),
    (r"odds|feed|price", "odds-feed", "medium", "odds/price feed trust", ["feed", "odds", "provider", "latency"]),
    (r"promo|bonus|freespin|free.?spin", "promo-abuse", "medium", "promo/bonus stacking surface", ["promo", "bonus", "freespin", "wagering"]),
    (r"refund|chargeback|settle", "settlement", "medium", "settlement/refund path", ["refund", "chargeback", "settlement"]),
    (r"auth|wallet|session", "authz-gap", "high", "wager/withdraw authorization check", ["session", "token", "authorization", "user_id"]),
    (r"config|gameconf|game conf", "config-mismatch", "medium", "server/client configuration drift", ["rtp", "max_bet", "denomination", "volatility"]),
    (r"proto|fuzz|frame", "proto-surface", "medium", "protocol frame parsing surface", ["0x", "proto", "frame", "opcode"]),
    (r"multiaccount|collusion|launder", "account-link", "high", "linked-account / collusion indicator", ["device_id", "ip", "fingerprint", "identical"]),
    (r"latency|timing", "timing", "low", "timing measurement in artifact", ["latency", "ms", "timestamp"]),

    # ---- detection / ev
    (r"sigma|rule", "detection-rule", "low", "detection rule content in artifact", ["detection:", "selection", "condition"]),
    (r"sigma|rule|coverage", "detection-gap", "!sigma-gap", "no detection rule / coverage marker in artifact", ["detection:", "selection", "title:"]),
    (r"etw|syscall|telemetry", "telemetry", "medium", "telemetry source addressable by the artifact", ["etw", "syscall", "provider", "monitor"]),
    (r"edr|av\b|antivirus", "av-posture", "medium", "AV/EDR state in artifact", ["defender", "quarantine", "signature", "enabled"]),
    (r"evasion|sandbox|packer|polyglot", "evasion", "high", "sandbox/AV evasion indicator", ["sleep", "sandbox", "upx", "debugger"]),
    (r"obfusc|string|entropy", "obfuscation", "medium", "obfuscated content in artifact", ["base64", "xor", "eval", "\\x"]),
    (r"siem|latency|alert|fidelity", "siem-pipeline", "low", "SIEM pipeline data in artifact", ["siem", "index", "alert", "latency"]),

    # ---- exploit
    (r"aslr|dep|cfi|protect|mitigation", "mitigation", "high", "binary mitigation posture", ["aslr", "dep", "cfi", "no pie"]),
    (r"gic|gadget|rop", "rop-gadget", "medium", "ROP gadget chain material", ["pop rdi", "ret", "syscall"]),
    (r"fuzz|corpus|crash", "crash-input", "medium", "crash/corpus input in artifact", ["crash", "fuzz", "seed", "0x"]),
    (r"heap|alloc", "heap-state", "medium", "heap allocator state in artifact", ["malloc", "heap", "chunk", "free("]),
    (r"syscall", "syscall-map", "low", "syscall surface in artifact", ["syscall", "int 0x80", "sysenter"]),
    (r"wasm", "wasm-module", "low", "wasm module in artifact", ["\\0asm", "wasm", "export"]),
    (r"debug|nday|browser", "debug-surface", "medium", "debug/attach surface present", ["debugger", "breakpoint", "attach"]),
    (r"sanitiz|asan|ubsan", "sanitizer", "medium", "sanitizer report in artifact", ["asan", "ubsan", "heap-buffer-overflow", "addresssanitizer"]),
    (r"payload|shellcode|cred", "payload", "high", "payload/loader indicator", ["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"]),

    # ---- forensics
    (r"evtx|event|etw|log", "event-artifact", "low", "event log artifact parsed", ["eventid", "event id", "level", "timestamp"]),
    (r"hive|registry|lnk|usb", "registry-artifact", "medium", "registry/USB artifact of interest", ["usbstore", "mounteddevices", "recentdocs", "lnk"]),
    (r"mft|journal|partition|apfs|fs-walk|carve", "filesystem-artifact", "medium", "filesystem records in artifact", ["mft", "inode", "ext4", "apfs", "ntfs"]),
    (r"mem|memory|swap|hiber|crash ?dump", "memory-artifact", "high", "memory image content of interest", ["lsass", "pagefile", "hiberfil", "process list"]),
    (r"cred|secret|password", "credential-material", "high", "credential material recovered from artifact", ["ntlm", "password", "sekrits", "hash"]),
    (r"malware|inject|ioc|hunt", "malware-indicator", "high", "malware indicator in artifact", ["runpe", "createremotethread", "0xdeadbeef", "cmd.exe"]),
    (r"browser|email|mobile|backup", "user-artifact", "medium", "user-data artifact of interest", ["history", "cookie", "sqlite", "mbox"]),
    (r"timeline", "timeline-entry", "low", "timeline entries extracted", ["timestamp", "2020-", "2021-", "2024-"]),
    (r"weblog|web", "web-attack", "high", "web attack trace in log artifact", ["union select", "../", "<script", "select * from"]),
    (r"antiforensic|shadow|clean", "anti-forensics", "medium", "anti-forensic / log-tampering indicator", ["deleted", "zeroed", "vssadmin", "cleared"]),
    (r"cloudlog", "cloud-log", "low", "cloud audit log artifact", ["eventname", "useridentity", "aws"]),

    # ---- malware
    (r"yara|signature", "yara-match", "high", "signature match in artifact", ["rule ", "matched", "yara"]),
    (r"ioc", "ioc", "high", "IOC present in artifact", ["http://", "https://", "\\d{1,3}\\.\\d{1,3}\\.", "domain"]),
    (r"import|pe|elf|macho", "import-table", "medium", "suspicious import in artifact", ["loadlibrary", "virtualalloc", "createremotethread", "socket"]),
    (r"dotnet|\.net|il\b|assembly", "dotnet-meta", "low", ".NET metadata in artifact", ["mscoree", "assembly", "bsjb"]),
    (r"java|dex|apk|class", "java-meta", "low", "Java/DEX metadata in artifact", ["dex\\n", "classes.dex", "java/lang"]),
    (r"deobf|obfusc", "deobfuscation", "medium", "obfuscation artifact", ["eval(", "fromcharcode", "base64", "xor"]),
    (r"shellcode", "shellcode", "high", "shellcode pattern in artifact", ["\\xfc\\xe8", "\\x90\\x90", "execve"]),
    (r"persist|cron|systemd|run key", "persistence", "high", "persistence mechanism in artifact", ["crontab", "systemd", "run key", "schtasks"]),
    (r"capa|behavior|capability", "capability", "medium", "mapped capability in artifact", ["capability", "behaviour", "memory", "file"]),
    (r"config|extract", "embedded-config", "medium", "embedded configuration in artifact", ["password", "config", "json", "key="]),
    (r"triage", "triage", "low", "triage summary of artifact", ["triage", "verdict", "score"]),
    (r"unpack", "packed", "medium", "packing/entropy indicator", ["upx", "packed", "entropy"]),

    # ---- mobile / binary clients
    (r"pin|ssl|tls", "pinning", "medium", "certificate pinning present", ["pinning", "network_security_config", "trustkit", "pins"]),
    (r"pin|ssl|tls", "!pinning", "!high", "no certificate pinning in the client", ["pinning", "network_security_config", "trustkit"]),
    (r"secret|key|token", "hardcoded-secret", "high", "hardcoded credential in the client", ["api_key", "secret", "bearer", "akia"]),
    (r"webview|urlscheme|ipc|intent", "webview-risk", "high", "webview / deep-link exposure", ["addjavascriptinterface", "loadurl", "urlscheme", "intent"]),
    (r"privacy|permission|manifest", "over-permission", "medium", "excessive permission requested", ["permission.", "read_contacts", "access_fine_location"]),
    (r"jailbreak|root|detect", "jailbreak-check", "low", "jailbreak/root detection present", ["jailbreak", "/system/bin/su", "magisk"]),
    (r"keychain|keystore|vault", "key-storage", "medium", "key storage usage in artifact", ["keychain", "keystore", "encryptedsharedpreferences"]),
    (r"update|ota", "update-check", "medium", "update mechanism in artifact", ["update", "ota", "version"]),
    (r"macho|ipa|ios", "macho", "low", "Mach-O/iOS binary in artifact", ["mach-o", "cafebabe", "lc_"]),
    (r"dex|apk|android", "dex", "low", "DEX/APK container in artifact", ["dex", "androidmanifest", "classes.dex"]),
    (r"frida|instrument|trace|dynamic", "instrumentation", "medium", "instrumentation hook surface", ["frida", "interceptor", "attach", "hook"]),
    (r"native|\.so|jni", "native-lib", "medium", "native library in artifact", ["\u007felF", "jni", "libc.so"]),
    (r"revers|static|analy", "binary-meta", "low", "binary analysis metadata", ["sections", "symbols", "strings"]),
    (r"config|manifest", "config-flag", "low", "config flag of interest", ["debuggable", "allowbackup", "cleartexttraffic"]),

    # ---- ot / firmware
    (r"crypto|encrypt|aes|key", "fw-crypto", "medium", "firmware crypto material / weak crypto", ["aes", "ecb", "hmac", "hardcoded key"]),
    (r"diff|sbom|report", "fw-inventory", "low", "firmware inventory in artifact", ["component", "version", "sbom"]),
    (r"extract|binwalk|squashfs|filesystem", "fw-filesystem", "low", "firmware filesystem in artifact", ["hsqs", "squashfs", "jffs2", "binwalk"]),
    (r"static|rtos|elf|uboot|uart", "fw-code", "medium", "firmware code / bootloader surface", ["elf", "u-boot", "rtos", "main("]),
    (r"backdoor|vendor|default", "backdoor", "high", "vendor backdoor / default credential", ["backdoor", "admin:admin", "default password", "telnetd"]),
    (r"modbus|mqtt|zigbee|zwave|lora|lorawan|homekit|matter|ics|dnp3|bacnet", "ot-protocol", "medium", "OT/IoT protocol surface in artifact", ["modbus", "mqtt", "zigbee", "lora", "bacnet"]),
    (r"jtag|spi|i2c|uart|glitch|sidechannel", "hw-interface", "medium", "hardware debug interface in artifact", ["jtag", "spi", "i2c", "uart", "swd"]),
    (r"emulat|fuzz", "emulation", "medium", "emulation/fuzz surface", ["qemu", "emulat", "fuzz", "0x"]),

    # ---- privacy / endpoint
    (r"cred|harvest|vault|keychain|lsass|token|ssh|browser", "credential-artifact", "high", "credential material present in artifact", ["password", "ntlm", "login data", "id_rsa", "private key"]),
    (r"sudo|suid|cron|systemd|privesc|exploit", "local-privesc", "high", "local privilege-escalation condition", ["nopasswd", "suid", "crontab", "-rwsr-xr-x"]),
    (r"history|mining|hil|recent", "user-history", "medium", "user activity history in artifact", ["history", "recent", "recentdocs", "psreadline"]),
    (r"dlp|exfil|tunnel|dns|icmp|http|pivot|c2|implant", "exfil-channel", "high", "tunnelling/exfiltration channel in artifact", ["dns", "icmp", "c2", "tunnel", "beacon"]),
    (r"container|docker|breakout|vlan|route|kernel", "boundary", "high", "isolation boundary condition in artifact", ["privileged", "cap_sys_admin", "host", "0.0.0.0/0"]),
    (r"wifi|wireless|802", "wireless", "medium", "wireless credential / config in artifact", ["ssid", "wpa", "psk", "wlan"]),
    (r"password.?spray|spray", "spray", "medium", "spray target list in artifact", ["users", "password", "spray"]),
    (r"scope|map", "scope", "low", "scope/plan inventory in artifact", ["scope", "target", "range"]),

    # ---- password
    (r"hash|hashid|combo|credstuff|markov", "hash-material", "medium", "hash/credential material in artifact", ["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":" ]),
    (r"crack|brute|spray|wifi|krb|keystore|archive", "crack-target", "medium", "crackable artifact in artifact", ["handshake", "wpa", "rc4-hmac", "pbkdf2", "portable"]),
    (r"db|probe|proto", "auth-surface", "medium", "authentication surface probed", ["login", "password", "auth", "401"]),

    # ---- social engineering
    (r"badge|physical|tailgate|lock|visitor|camera|survey", "physical", "medium", "physical-security observation in artifact", ["badge", "door", "camera", "visitor", "escort"]),
    (r"persona|breach|profile|culture|metrics|report", "osint-persona", "medium", "OSINT persona material in artifact", ["email", "linkedin", "breach", "password"]),

    # ---- wireless / rfid
    (r"wifi|wlan|802\.11|eap|pmkid|handshake|ssid|krack|wps|roaming|beacon|monitor|channel", "wifi-marker", "medium", "802.11 artifact content detected", ["0x0800", "beacon", "eapol", "802.11", "probe"]),
    (r"handshake|eapol|pmkid|krack|wps", "!eapol", "!medium", "no EAPOL/handshake frames in the capture", ["0x888e", "eapol", "pmkid"]),
    (r"ble|bluetooth|bt|gatt|hci|mesh", "ble-marker", "medium", "BLE/HCI artifact content detected", ["adv_ind", "att_", "hci", "ble", "gatt"]),
    (r"rfid|mifare|desfire|nfc|ndef", "rfid-marker", "medium", "RFID/NFC artifact content detected", ["uid", "mifare", "ndef", "atqa", "sak"]),
    (r"nfc|ndef|tpms|pocsag|flex|ism|sdr|iq\b", "rf-marker", "low", "RF/ISM artifact content detected", ["ndf", "pocsag", "flex", "tpms"]),
    (r"ble|bluetooth|wifi|rfid|nfc|sdr|ism|tpms|pocsag|replay|pinfish|wps|krack", "weak-crypto", "high", "weak pairing/keys found in artifact", ["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"]),
]

# ---------------------------------------------------------------- per-crate bits

DEVICE = {
    "wf": ["/sys/class/bluetooth/hci0", "/sys/class/ieee80211", "/dev/rfkill", "/sys/class/net"],
    "db": ["/sys/kernel/debug", "/dev/mem"],
    "ot": ["/dev/ttyUSB0", "/dev/ttyACM0", "/dev/spidev0.0", "/dev/i2c-0", "/sys/bus/usb/devices"],
    "ex": ["/proc/sys/kernel/randomize_va_space", "/dev/ptrace"],
    "fx": ["/dev/mem", "/dev/kmem", "/sys/kernel/debug"],
    "pe": ["/proc/self/status", "/proc/sys/kernel/yama/ptrace_scope"],
}

PORTS = {
    "ad": [88, 389, 445, 636, 3268, 5985, 9389],
    "cl": [443, 6443, 2375, 10250],
    "cx": [80, 443, 8080, 9090, 5432, 6379],
    "db": [3306, 5432, 6379, 27017, 9200, 1433],
    "ot": [1883, 502, 47808, 8883, 5683],
    "pe": [22, 445, 3389, 5985, 8080],
    "pw": [22, 80, 443, 445, 3389, 3306, 5432, 21],
    "ev": [514, 1514, 9200, 5601],
    "wf": [80, 443],
    "ma": [80, 443, 8080],
    "mb": [80, 443],
    "ex": [80, 443],
    "fx": [80, 443],
    "ai": [80, 443, 8000, 11434],
    "bc": [8545, 8546, 443],
    "se": [80, 443],
    "ns": [53, 389, 80, 443],
    "dns": [53],
}

PARSER_RULES = [
    (r"pcap|capture|monitor|handshake|eapol|pmkid|krack|beacon|probe|iq|bits dump|hci log|snoop", "Pcap"),
    (r"\bjson\b|export|manifest|api|rest|response|api spec", "Json"),
    (r"hash.?list|combo|hashid|hash", "Hashes"),
    (r"dir\b|directory|tree|repo|tree-walk|bundle|firmware image", "Dir"),
    (r"binary|\.bin|elf|pe\b|macho|dex|apk|ipa|firmware|image|dump\b|memory|mem image|hive|regf|disk|partition", "Binary"),
]


def parser_for(purpose: str, kind: str) -> str:
    p = purpose.lower()
    for rx, name in PARSER_RULES:
        if re.search(rx, p):
            return name
    return "Dir" if kind == "dircan" else "Text"


def artifact_arg_for(purpose: str, args) -> str:
    p = purpose.lower()
    if re.search(r"pcap|capture|handshake|eapol|iq file", p):
        return "pcap"
    if re.search(r"dump|dumps|memory image|firmware image|disk image", p):
        return "dump"
    if re.search(r"export|json", p):
        return "export"
    if re.search(r"log", p):
        return "log"
    if re.search(r"config|policy|manifest|hcl", p):
        return "config"
    if re.search(r"ledger|hash list|combo list", p):
        return "ledger"
    for a in ("file", "dir", "path", "input"):
        if a in args:
            return a
    return "file"


def checks_for(purpose: str):
    text = purpose
    out = []
    seen = set()
    for rx, key, sev, title, needles in CATALOG:
        if re.search(rx, text, re.I):
            base = key.lstrip("!")
            if base in seen:
                continue
            seen.add(base)
            out.append({"key": key, "sev": sev.lstrip("!"), "title": title, "needles": needles})
        if len(out) >= 6:
            break
    if not out:
        out.append({
            "key": "artifact-marker", "sev": "low",
            "title": "artifact carries content relevant to the tool subject",
            "needles": ["error", "warning", "success", "true"],
        })
    return out


def esc(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def inv_items():
    inv = json.load(open("/tmp/inv.json"))
    return [x for x in inv if x["kind"] in ("plan", "dircan")]


def roster_purposes(crate):
    src = open(f"{ROOT}/crates/rtools-{crate}/src/roster.rs").read()
    return dict((m.group(1), m.group(2)) for m in re.finditer(r'\("([\w-]+)",\s*"([^"]*)"', src))


def tool_id_map(crate):
    t = open(f"{ROOT}/crates/rtools-{crate}/src/tool.rs").read()
    m = dict(re.findall(r'"([\w-]+)"\s*=>\s*tools_\w+::(\w+)', t))
    return m  # fn -> id


def main():
    inv = inv_items()
    made = {}
    for x in inv:
        crate = x["crate"]
        purp = roster_purposes(crate)
        tmap = tool_id_map(crate)
        tid = tmap.get(x["fn"], f"{crate}-{x['fn'].replace('_','-')}")
        purpose = purp.get(tid, "")
        made.setdefault(crate, []).append({
            "fn": x["fn"], "id": tid, "kind": x["kind"], "purpose": purpose,
        })
    total = 0
    for crate, items in made.items():
        lines = [
            f"//! Generated specx specs for CAT `{crate}` — one real Spec per tool.",
            "//!",
            "//! Regenerate with `python3 scripts/gen_specs.py`.",
            "",
            "use rtools_core::specx::{Check, Parser, Spec};",
            "",
        ]
        for it in sorted(items, key=lambda i: i["id"]):
            purpose = it["purpose"] or it["id"]
            parser = parser_for(purpose, it["kind"])
            aarg = artifact_arg_for(purpose, ["file", "dir"])
            checks = checks_for(purpose)
            ports = PORTS.get(crate, [80, 443])
            device = DEVICE.get(crate, [])
            lines.append(f"/// `{it['id']}` — {purpose}")
            lines.append(f"pub static {it['fn'].upper()}: Spec = Spec {{")
            lines.append(f'    tool: "{it["id"]}",')
            lines.append(f'    subject: "{esc(purpose[:110])}",')
            lines.append(f"    parser: Parser::{parser},")
            lines.append(f'    artifact_arg: "{aarg}",')
            lines.append(f'    hint: "--{aarg} <path> | --target <host>",')
            lines.append("    checks: &[")
            for c in checks:
                nd = ", ".join(f'"{esc(n)}"' for n in c["needles"])
                lines.append(f'        Check {{ key: "{c["key"]}", sev: "{c["sev"]}", title: "{esc(c["title"])}", needles: &[{nd}] }},')
            lines.append("    ],")
            lines.append("    ports: &[" + ", ".join(str(p) for p in ports) + "],")
            lines.append("    device: &[" + ", ".join(f'"{d}"' for d in device) + "],")
            lines.append("};")
            lines.append("")
            total += 1
        lines.append(f"/// All `{crate}` specs, keyed by tool id at runtime via [`SPECS`].")
        lines.append(f"pub static SPECS: &[(&str, &Spec)] = &[")
        for it in sorted(items, key=lambda i: i["id"]):
            lines.append(f'    ("{it["id"]}", &{it["fn"].upper()}),')
        lines.append("];")
        lines.append("")
        out = f"{ROOT}/crates/rtools-{crate}/src/specs_{crate}.rs"
        open(out, "w").write("\n".join(lines))
        print(f"wrote {out}  ({len(items)} specs)")
    print("total", total)


if __name__ == "__main__":
    main()
