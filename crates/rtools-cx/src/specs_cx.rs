//! Generated specx specs for CAT `cx` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `cx-affiliate-fraud` — affiliate/CPA abuse analysis: fake FTDs, cookie-stuffing detection validation
pub static AFFILIATE_FRAUD: Spec = Spec {
    tool: "cx-affiliate-fraud",
    subject: "affiliate/CPA abuse analysis: fake FTDs, cookie-stuffing detection validation",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-balance-cache` — balance consistency across caches/replicas: stale-balance spend windows
pub static BALANCE_CACHE: Spec = Spec {
    tool: "cx-balance-cache",
    subject: "balance consistency across caches/replicas: stale-balance spend windows",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-bot-sim` — bot/RTC detection validation: timing entropy, action patterns (staging)
pub static BOT_SIM: Spec = Spec {
    tool: "cx-bot-sim",
    subject: "bot/RTC detection validation: timing entropy, action patterns (staging)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "obfuscation", sev: "medium", title: "obfuscated content in artifact", needles: &["base64", "xor", "eval", "\\x"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-cashout-race` — cash-out timing abuse: latency between event and price suspension
pub static CASHOUT_RACE: Spec = Spec {
    tool: "cx-cashout-race",
    subject: "cash-out timing abuse: latency between event and price suspension",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "odds-feed", sev: "medium", title: "odds/price feed trust", needles: &["feed", "odds", "provider", "latency"] },
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "siem-pipeline", sev: "low", title: "SIEM pipeline data in artifact", needles: &["siem", "index", "alert", "latency"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-client-tamper` — client-side game tampering analysis: HTML5/Unity/mobile clients (lab builds)
pub static CLIENT_TAMPER: Spec = Spec {
    tool: "cx-client-tamper",
    subject: "client-side game tampering analysis: HTML5/Unity/mobile clients (lab builds)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "user-artifact", sev: "medium", title: "user-data artifact of interest", needles: &["history", "cookie", "sqlite", "mbox"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-collusion-sim` — collusion detection validation: chip-dumping patterns, soft-play (poker/peer games, staging)
pub static COLLUSION_SIM: Spec = Spec {
    tool: "cx-collusion-sim",
    subject: "collusion detection validation: chip-dumping patterns, soft-play (poker/peer games, staging)",
    parser: Parser::Text,
    artifact_arg: "dump",
    hint: "--dump <path> | --target <host>",
    checks: &[
        Check { key: "account-link", sev: "high", title: "linked-account / collusion indicator", needles: &["device_id", "ip", "fingerprint", "identical"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-currency-round` — currency/rounding exploitation tests: conversion round-trips, micro-deposits, denomination abuse
pub static CURRENCY_ROUND: Spec = Spec {
    tool: "cx-currency-round",
    subject: "currency/rounding exploitation tests: conversion round-trips, micro-deposits, denomination abuse",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "arithmetic", sev: "medium", title: "unsafe arithmetic", needles: &["unchecked", "block.timestamp", "mul(", "div("] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "local-privesc", sev: "high", title: "local privilege-escalation condition", needles: &["nopasswd", "suid", "crontab", "-rwsr-xr-x"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-exchange-match` — exchange/market-maker logic tests: order matching, partial fills, self-trade
pub static EXCHANGE_MATCH: Spec = Spec {
    tool: "cx-exchange-match",
    subject: "exchange/market-maker logic tests: order matching, partial fills, self-trade",
    parser: Parser::Binary,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-freespin-state` — free-spin/bonus-round state machine: retrigger, cancel, resume abuse
pub static FREESPIN_STATE: Spec = Spec {
    tool: "cx-freespin-state",
    subject: "free-spin/bonus-round state machine: retrigger, cancel, resume abuse",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "arithmetic", sev: "medium", title: "unsafe arithmetic", needles: &["unchecked", "block.timestamp", "mul(", "div("] },
        Check { key: "promo-abuse", sev: "medium", title: "promo/bonus stacking surface", needles: &["promo", "bonus", "freespin", "wagering"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-gameconf-audit` — game configuration review: RTP versions per market, max-win caps, feature toggles
pub static GAMECONF_AUDIT: Spec = Spec {
    tool: "cx-gameconf-audit",
    subject: "game configuration review: RTP versions per market, max-win caps, feature toggles",
    parser: Parser::Text,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-inplay-latency` — in-play latency mapping: bet-acceptance delay vs event reality
pub static INPLAY_LATENCY: Spec = Spec {
    tool: "cx-inplay-latency",
    subject: "in-play latency mapping: bet-acceptance delay vs event reality",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "siem-pipeline", sev: "low", title: "SIEM pipeline data in artifact", needles: &["siem", "index", "alert", "latency"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "scope", sev: "low", title: "scope/plan inventory in artifact", needles: &["scope", "target", "range"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-jackpot-audit` — progressive jackpot integrity: contribution, eligibility, win distribution
pub static JACKPOT_AUDIT: Spec = Spec {
    tool: "cx-jackpot-audit",
    subject: "progressive jackpot integrity: contribution, eligibility, win distribution",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "jackpot-logic", sev: "high", title: "jackpot/payout logic condition", needles: &["jackpot", "payout", "contribution"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-live-rng-audit` — live-dealer-adjacent RNG (card shufflers, auto-roulette) metadata review
pub static LIVE_RNG_AUDIT: Spec = Spec {
    tool: "cx-live-rng-audit",
    subject: "live-dealer-adjacent RNG (card shufflers, auto-roulette) metadata review",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "weak-rng", sev: "high", title: "predictable RNG state", needles: &["math.random", "mt19937", "seed", "rand()"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-live-timing` — live-dealer bet-timing windows: bet-after-outcome acceptance (lab/staging streams)
pub static LIVE_TIMING: Spec = Spec {
    tool: "cx-live-timing",
    subject: "live-dealer bet-timing windows: bet-after-outcome acceptance (lab/staging streams)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-multiaccount-detect` — multi-accounting detection validation: device/IP/behavior linkage efficacy
pub static MULTIACCOUNT_DETECT: Spec = Spec {
    tool: "cx-multiaccount-detect",
    subject: "multi-accounting detection validation: device/IP/behavior linkage efficacy",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "capability", sev: "medium", title: "mapped capability in artifact", needles: &["capability", "behaviour", "memory", "file"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-odds-feed` — odds-feed integrity: feed tampering, stale-odds acceptance, source trust
pub static ODDS_FEED: Spec = Spec {
    tool: "cx-odds-feed",
    subject: "odds-feed integrity: feed tampering, stale-odds acceptance, source trust",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "odds-feed", sev: "medium", title: "odds/price feed trust", needles: &["feed", "odds", "provider", "latency"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-promo-stack` — promo stacking/chaining tests: parallel bonuses, referral loops, cashback overlap
pub static PROMO_STACK: Spec = Spec {
    tool: "cx-promo-stack",
    subject: "promo stacking/chaining tests: parallel bonuses, referral loops, cashback overlap",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "promo-abuse", sev: "medium", title: "promo/bonus stacking surface", needles: &["promo", "bonus", "freespin", "wagering"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-proto-fuzz` — stateful game-protocol fuzzer: sequence, timing, field mutation
pub static PROTO_FUZZ: Spec = Spec {
    tool: "cx-proto-fuzz",
    subject: "stateful game-protocol fuzzer: sequence, timing, field mutation",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-proto-map` — game/RGS protocol modeling: round state machine (bet→spin→settle), message grammar
pub static PROTO_MAP: Spec = Spec {
    tool: "cx-proto-map",
    subject: "game/RGS protocol modeling: round state machine (bet→spin→settle), message grammar",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "arithmetic", sev: "medium", title: "unsafe arithmetic", needles: &["unchecked", "block.timestamp", "mul(", "div("] },
        Check { key: "settlement", sev: "medium", title: "settlement/refund path", needles: &["refund", "chargeback", "settlement"] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "pinning", sev: "medium", title: "certificate pinning present", needles: &["pinning", "network_security_config", "trustkit", "pins"] },
        Check { key: "hw-interface", sev: "medium", title: "hardware debug interface in artifact", needles: &["jtag", "spi", "i2c", "uart", "swd"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-race` — race-condition engine for money ops: wager double-settle, bonus double-claim, concurrent withdraw
pub static RACE: Spec = Spec {
    tool: "cx-race",
    subject: "race-condition engine for money ops: wager double-settle, bonus double-claim, concurrent withdraw",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "race-condition", sev: "high", title: "non-atomic wager/credit sequence", needles: &["lock", "transaction", "concurrent", "idempot"] },
        Check { key: "promo-abuse", sev: "medium", title: "promo/bonus stacking surface", needles: &["promo", "bonus", "freespin", "wagering"] },
        Check { key: "settlement", sev: "medium", title: "settlement/refund path", needles: &["refund", "chargeback", "settlement"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-refund-chargeback` — refund/chargeback flow abuse analysis: double-refund, refund-after-play
pub static REFUND_CHARGEBACK: Spec = Spec {
    tool: "cx-refund-chargeback",
    subject: "refund/chargeback flow abuse analysis: double-refund, refund-after-play",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "race-condition", sev: "high", title: "non-atomic wager/credit sequence", needles: &["lock", "transaction", "concurrent", "idempot"] },
        Check { key: "settlement", sev: "medium", title: "settlement/refund path", needles: &["refund", "chargeback", "settlement"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "ble-marker", sev: "medium", title: "BLE/HCI artifact content detected", needles: &["adv_ind", "att_", "hci", "ble", "gatt"] },
        Check { key: "weak-crypto", sev: "high", title: "weak pairing/keys found in artifact", needles: &["just works", "default key", "ffffffffffff", "a0a1a2a3", "nopass"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-replay-test` — round/bet replay integrity: idempotency keys, nonce handling, resubmission
pub static REPLAY_TEST: Spec = Spec {
    tool: "cx-replay-test",
    subject: "round/bet replay integrity: idempotency keys, nonce handling, resubmission",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "arithmetic", sev: "medium", title: "unsafe arithmetic", needles: &["unchecked", "block.timestamp", "mul(", "div("] },
        Check { key: "sig-replay", sev: "high", title: "signature check missing nonce/chain binding", needles: &["ecrecover", "keccak256", "nonce"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-settle-audit` — bet settlement integrity: re-grade abuse, void logic, dead-heat rules
pub static SETTLE_AUDIT: Spec = Spec {
    tool: "cx-settle-audit",
    subject: "bet settlement integrity: re-grade abuse, void logic, dead-heat rules",
    parser: Parser::Text,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "settlement", sev: "medium", title: "settlement/refund path", needles: &["refund", "chargeback", "settlement"] },
        Check { key: "detection-rule", sev: "low", title: "detection rule content in artifact", needles: &["detection:", "selection", "condition"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-vendor-trust` — operator↔vendor (seamless wallet) trust testing: callback auth, transfer semantics
pub static VENDOR_TRUST: Spec = Spec {
    tool: "cx-vendor-trust",
    subject: "operator↔vendor (seamless wallet) trust testing: callback auth, transfer semantics",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "authz-gap", sev: "high", title: "wager/withdraw authorization check", needles: &["session", "token", "authorization", "user_id"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "backdoor", sev: "high", title: "vendor backdoor / default credential", needles: &["backdoor", "admin:admin", "default password", "telnetd"] },
        Check { key: "ot-protocol", sev: "medium", title: "OT/IoT protocol surface in artifact", needles: &["modbus", "mqtt", "zigbee", "lora", "bacnet"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-wager-launder` — bonus-to-cash conversion path analysis: minimum-risk conversion detection (defensive)
pub static WAGER_LAUNDER: Spec = Spec {
    tool: "cx-wager-launder",
    subject: "bonus-to-cash conversion path analysis: minimum-risk conversion detection (defensive)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "promo-abuse", sev: "medium", title: "promo/bonus stacking surface", needles: &["promo", "bonus", "freespin", "wagering"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// `cx-wallet-authz` — wallet/balance endpoint authz: cross-player reads, tenant leaks
pub static WALLET_AUTHZ: Spec = Spec {
    tool: "cx-wallet-authz",
    subject: "wallet/balance endpoint authz: cross-player reads, tenant leaks",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "exfil-channel", sev: "high", title: "outbound channel that can carry model data", needles: &["http://", "https://", "markdown image", "webhook"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "authz-gap", sev: "high", title: "wager/withdraw authorization check", needles: &["session", "token", "authorization", "user_id"] },
    ],
    ports: &[80, 443, 8080, 9090, 5432, 6379],
    device: &[],
};

/// All `cx` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("cx-affiliate-fraud", &AFFILIATE_FRAUD),
    ("cx-balance-cache", &BALANCE_CACHE),
    ("cx-bot-sim", &BOT_SIM),
    ("cx-cashout-race", &CASHOUT_RACE),
    ("cx-client-tamper", &CLIENT_TAMPER),
    ("cx-collusion-sim", &COLLUSION_SIM),
    ("cx-currency-round", &CURRENCY_ROUND),
    ("cx-exchange-match", &EXCHANGE_MATCH),
    ("cx-freespin-state", &FREESPIN_STATE),
    ("cx-gameconf-audit", &GAMECONF_AUDIT),
    ("cx-inplay-latency", &INPLAY_LATENCY),
    ("cx-jackpot-audit", &JACKPOT_AUDIT),
    ("cx-live-rng-audit", &LIVE_RNG_AUDIT),
    ("cx-live-timing", &LIVE_TIMING),
    ("cx-multiaccount-detect", &MULTIACCOUNT_DETECT),
    ("cx-odds-feed", &ODDS_FEED),
    ("cx-promo-stack", &PROMO_STACK),
    ("cx-proto-fuzz", &PROTO_FUZZ),
    ("cx-proto-map", &PROTO_MAP),
    ("cx-race", &RACE),
    ("cx-refund-chargeback", &REFUND_CHARGEBACK),
    ("cx-replay-test", &REPLAY_TEST),
    ("cx-settle-audit", &SETTLE_AUDIT),
    ("cx-vendor-trust", &VENDOR_TRUST),
    ("cx-wager-launder", &WAGER_LAUNDER),
    ("cx-wallet-authz", &WALLET_AUTHZ),
];
