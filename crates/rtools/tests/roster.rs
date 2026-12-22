//! Roster integrity — the final gate for "every tool id implemented".
//!
//! Locks the exact counts per category (760 across CAT 01–21 + 17 in CAT 22),
//! id uniqueness, prefix discipline, and the non-empty purpose/classic rows.

use std::collections::BTreeSet;

use rtools::{all_tool_ids, category_of, CATEGORIES, CORE_TOOLS};

/// The published roster counts, CAT 01..CAT 21, from `docs/rtools-README.md`.
const EXPECTED_PER_CATEGORY: [usize; 21] = [
    60, // rc  Recon & OSINT
    50, // ns  Network
    60, // wb  Web
    35, // ap  API
    25, // pr  Proxy
    45, // db  Database
    50, // ad  AD/Windows
    45, // cl  Cloud/CI-CD
    35, // mb  Mobile & Desktop
    30, // wf  Wireless & RF
    35, // ot  IoT/OT/ICS
    40, // cx  Casino & Gaming
    25, // bc  Crypto & Web3
    25, // ai  AI/LLM
    40, // ex  Exploitation & Fuzzing
    40, // pe  Post-Exploitation & C2
    25, // ev  Evasion & OPSEC
    30, // fx  Forensics & IR
    25, // ma  Malware Analysis
    20, // pw  Passwords & Cracking
    20, // se  Social Engineering & Physical
];

#[test]
fn category_count_and_titles_are_stable() {
    assert_eq!(CATEGORIES.len(), 21, "CAT 01..CAT 21");
    for (i, c) in CATEGORIES.iter().enumerate() {
        assert!(!c.title.is_empty(), "category {} has a title", c.id);
        assert_eq!(c.tools.len(), EXPECTED_PER_CATEGORY[i], "category {}", c.id);
    }
}

#[test]
fn roster_totals_777() {
    let cat_total: usize = CATEGORIES.iter().map(|c| c.tools.len()).sum();
    assert_eq!(cat_total, 760, "CAT 01..21 rows");
    assert_eq!(CORE_TOOLS.len(), 17, "CAT 22 rows");
    let ids = all_tool_ids();
    assert_eq!(ids.len(), 777, "deduped suite total");
}

#[test]
fn every_tool_id_is_unique_and_self_prefixed() {
    let mut seen = BTreeSet::new();
    for c in CATEGORIES {
        for (id, purpose, classic) in c.tools {
            assert!(seen.insert(*id), "duplicate tool id: {id}");
            assert!(
                id.starts_with(&format!("{}-", c.id)),
                "{id} does not start with its category prefix {}-",
                c.id
            );
            assert!(!purpose.trim().is_empty(), "{id}: empty purpose");
            assert!(!classic.trim().is_empty(), "{id}: empty classic equivalent");
        }
    }
    for (id, purpose, classic) in CORE_TOOLS {
        assert!(seen.insert(*id), "duplicate CAT 22 id: {id}");
        assert!(id.starts_with("rtools-"), "{id} must be rtools-prefixed");
        assert!(!purpose.trim().is_empty(), "{id}: empty purpose");
        assert!(!classic.trim().is_empty(), "{id}: empty classic equivalent");
    }
}

#[test]
fn category_of_resolves_every_non_core_id() {
    for c in CATEGORIES {
        for (id, _, _) in c.tools {
            let cat = category_of(id);
            assert!(cat.is_some(), "category_of({id}) failed");
            assert_eq!(cat.unwrap().id, c.id, "category_of({id}) wrong category");
        }
    }
    for (id, _, _) in CORE_TOOLS {
        assert!(category_of(id).is_none(), "{id} is CAT 22 (core-owned)");
        assert!(rtools::is_tool(id));
    }
}

#[test]
fn core_category_prefixes_match_the_facade() {
    // cat22_impl::CATEGORY_PREFIXES (playbook registration check) must list
    // exactly the 21 facade category ids.
    let mut from_core: Vec<&str> = rtools::rtools_core::cat22_impl::CATEGORY_PREFIXES.to_vec();
    from_core.sort_unstable();
    let mut from_facade: Vec<&str> = CATEGORIES.iter().map(|c| c.id).collect();
    from_facade.sort_unstable();
    assert_eq!(from_core, from_facade);
}

#[test]
fn is_tool_accepts_sample_and_rejects_unknowns() {
    for id in ["rc-dnsresolve", "ns-connectscan", "cx-rng-stats", "rtools-report-pro"] {
        assert!(rtools::is_tool(id), "{id} must be a known tool");
    }
    for id in ["rc-nope", "nope", "rtools-nope", "zz-nope", ""] {
        assert!(!rtools::is_tool(id), "{id} must not be a known tool");
    }
}
