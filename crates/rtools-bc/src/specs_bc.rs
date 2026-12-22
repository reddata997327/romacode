//! Generated specx specs for CAT `bc` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `bc-access-control` — role/ownership analysis: admin functions, timelock gaps, proxy admin keys
pub static ACCESS_CONTROL: Spec = Spec {
    tool: "bc-access-control",
    subject: "role/ownership analysis: admin functions, timelock gaps, proxy admin keys",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "access-control", sev: "high", title: "unguarded privileged function", needles: &["onlyowner", "tx.origin", "require(msg.sender", "selfdestruct"] },
        Check { key: "proxy-upgrade", sev: "medium", title: "upgradeable proxy storage risk", needles: &["implementation", "upgrade", "initializer"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-account-abstraction` — ERC-4337 surface: paymaster/bundler/entrypoint trust review
pub static ACCOUNT_ABSTRACTION: Spec = Spec {
    tool: "bc-account-abstraction",
    subject: "ERC-4337 surface: paymaster/bundler/entrypoint trust review",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-chain-reorg` — reorg-resistance review for integrations: confirmation policies
pub static CHAIN_REORG: Spec = Spec {
    tool: "bc-chain-reorg",
    subject: "reorg-resistance review for integrations: confirmation policies",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "reorg", sev: "medium", title: "chain-reorg assumption", needles: &["block.number", "confirmations", "reorg"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-fuzz-contract` — property-based contract fuzzing on local EVM
pub static FUZZ_CONTRACT: Spec = Spec {
    tool: "bc-fuzz-contract",
    subject: "property-based contract fuzzing on local EVM",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "contract-source", sev: "low", title: "solidity source present in artifact", needles: &["pragma solidity", "contract ", "function "] },
        Check { key: "proto-surface", sev: "medium", title: "protocol frame parsing surface", needles: &["0x", "proto", "frame", "opcode"] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "crash-input", sev: "medium", title: "crash/corpus input in artifact", needles: &["crash", "fuzz", "seed", "0x"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "emulation", sev: "medium", title: "emulation/fuzz surface", needles: &["qemu", "emulat", "fuzz", "0x"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-gas-grief` — gas-griefing/DoS surface: unbounded loops, external-call bombs
pub static GAS_GRIEF: Spec = Spec {
    tool: "bc-gas-grief",
    subject: "gas-griefing/DoS surface: unbounded loops, external-call bombs",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "gas-grief", sev: "low", title: "gas-griefing loop", needles: &["for (", "while (", "gasleft"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-hash-audit` — hash/MAC usage audit: length-extension surfaces, homebrew MACs, timing-safe compares
pub static HASH_AUDIT: Spec = Spec {
    tool: "bc-hash-audit",
    subject: "hash/MAC usage audit: length-extension surfaces, homebrew MACs, timing-safe compares",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "timing", sev: "low", title: "timing measurement in artifact", needles: &["latency", "ms", "timestamp"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-hw-wallet-int` — hardware-wallet integration review: display-vs-sign integrity, blind-sign paths
pub static HW_WALLET_INT: Spec = Spec {
    tool: "bc-hw-wallet-int",
    subject: "hardware-wallet integration review: display-vs-sign integrity, blind-sign paths",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-oracle-manip` — oracle-manipulation feasibility: price-dependency analysis (fork simulation)
pub static ORACLE_MANIP: Spec = Spec {
    tool: "bc-oracle-manip",
    subject: "oracle-manipulation feasibility: price-dependency analysis (fork simulation)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "oracle-manip", sev: "high", title: "price oracle read from a manipulable source", needles: &["getreserves", "spot_price", "twap", "slot0"] },
        Check { key: "vuln-dependency", sev: "medium", title: "known-vulnerable dependency", needles: &["cve-", "high", "critical"] },
        Check { key: "odds-feed", sev: "medium", title: "odds/price feed trust", needles: &["feed", "odds", "provider", "latency"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-proxy-audit` — proxy/upgradeability review: storage collisions, implementation trust
pub static PROXY_AUDIT: Spec = Spec {
    tool: "bc-proxy-audit",
    subject: "proxy/upgradeability review: storage collisions, implementation trust",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "proxy-upgrade", sev: "medium", title: "upgradeable proxy storage risk", needles: &["implementation", "upgrade", "initializer"] },
        Check { key: "public-storage", sev: "high", title: "public / anonymous storage access", needles: &["public-read", "allusers", "anonymous", "principal: \"*\""] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-reentrancy-check` — reentrancy/cross-function reentrancy focused analysis
pub static REENTRANCY_CHECK: Spec = Spec {
    tool: "bc-reentrancy-check",
    subject: "reentrancy/cross-function reentrancy focused analysis",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "app-secret", sev: "high", title: "application secret/certificate in artifact", needles: &["client_secret", "tenant", "serviceprincipal"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-static-scan` — Solidity/Vyper static analysis: known patterns, dangerous calls
pub static STATIC_SCAN: Spec = Spec {
    tool: "bc-static-scan",
    subject: "Solidity/Vyper static analysis: known patterns, dangerous calls",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "reentrancy", sev: "high", title: "external call before state update", needles: &["call{value", ".call(", "delegatecall", "transfer("] },
        Check { key: "contract-source", sev: "low", title: "solidity source present in artifact", needles: &["pragma solidity", "contract ", "function "] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-code", sev: "medium", title: "firmware code / bootloader surface", needles: &["elf", "u-boot", "rtos", "main("] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-token-logic` — ERC20/721/1155 logic edge cases: fee-on-transfer, rebasing, hooks
pub static TOKEN_LOGIC: Spec = Spec {
    tool: "bc-token-logic",
    subject: "ERC20/721/1155 logic edge cases: fee-on-transfer, rebasing, hooks",
    parser: Parser::Dir,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "token-approval", sev: "medium", title: "unbounded token approval", needles: &["approve(", "type(uint256).max", "permit("] },
        Check { key: "rop-gadget", sev: "medium", title: "ROP gadget chain material", needles: &["pop rdi", "ret", "syscall"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-vrf-audit` — on-chain randomness (VRF/commit-reveal/blockhash) misuse detection
pub static VRF_AUDIT: Spec = Spec {
    tool: "bc-vrf-audit",
    subject: "on-chain randomness (VRF/commit-reveal/blockhash) misuse detection",
    parser: Parser::Hashes,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "weak-rng", sev: "high", title: "predictable RNG state", needles: &["math.random", "mt19937", "seed", "rand()"] },
        Check { key: "jailbreak-check", sev: "low", title: "jailbreak/root detection present", needles: &["jailbreak", "/system/bin/su", "magisk"] },
        Check { key: "hash-material", sev: "medium", title: "hash/credential material in artifact", needles: &["$2y$", "$6$", "5f4dcc3b5aa765d61d8327deb882cf99", ":"] },
        Check { key: "physical", sev: "medium", title: "physical-security observation in artifact", needles: &["badge", "door", "camera", "visitor", "escort"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// `bc-wallet-connect` — WalletConnect/dApp session security: session hijack surface, message-signing abuse
pub static WALLET_CONNECT: Spec = Spec {
    tool: "bc-wallet-connect",
    subject: "WalletConnect/dApp session security: session hijack surface, message-signing abuse",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
    ],
    ports: &[8545, 8546, 443],
    device: &[],
};

/// All `bc` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("bc-access-control", &ACCESS_CONTROL),
    ("bc-account-abstraction", &ACCOUNT_ABSTRACTION),
    ("bc-chain-reorg", &CHAIN_REORG),
    ("bc-fuzz-contract", &FUZZ_CONTRACT),
    ("bc-gas-grief", &GAS_GRIEF),
    ("bc-hash-audit", &HASH_AUDIT),
    ("bc-hw-wallet-int", &HW_WALLET_INT),
    ("bc-oracle-manip", &ORACLE_MANIP),
    ("bc-proxy-audit", &PROXY_AUDIT),
    ("bc-reentrancy-check", &REENTRANCY_CHECK),
    ("bc-static-scan", &STATIC_SCAN),
    ("bc-token-logic", &TOKEN_LOGIC),
    ("bc-vrf-audit", &VRF_AUDIT),
    ("bc-wallet-connect", &WALLET_CONNECT),
];
