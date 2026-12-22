//! Generated CAT 22 roster (rtools — Graph & Reporting).

pub static TOOLS: &[(&str, &str, &str)] = &[
    ("rtools-diff", "graph diff: node/edge/attr changes between two engagement states or runs", "git-diff for target graphs, novel class"),
    ("rtools-merge", "multi-operator graph merge: combine parallel operators' fragments with attestation", "novel class"),
    ("rtools-rank", "attack-path ranking: score all paths external→crown-jewel by exploitability", "BloodHound path queries, generalized + scored"),
    ("rtools-crownjewel", "crown-jewel centrality analysis: which assets are most impactful if reached", "manual impact modeling, graph-native"),
    ("rtools-blastradius", "compromise simulation: given node X owned, what's reachable in N hops", "manual blast-radius analysis, executable"),
    ("rtools-hypothesis", "hypothesis ledger manager: HYP→TEST→VALID|NEG lifecycle as first-class records", "manual hypotheses.md, structured"),
    ("rtools-watch", "continuous graph monitor: re-ingest on schedule, alert on defined deltas", "cron + diff, productized"),
    ("rtools-report-pro", "report studio: templates (exec/technical/retest), branding, multi-format", "Dradis/Serpico-class, rtools-native"),
    ("rtools-compliance-map", "compliance crosswalk: findings → PCI-DSS/GLI-19/GLI-33/OWASP/ISO27001/NIST controls", "manual mapping spreadsheets, executable"),
    ("rtools-evidence-pack", "evidence packager: hash-manifested bundle of ev/ + chain-of-custody record", "manual zipping + hashing, tooled"),
    ("rtools-retest-track", "remediation/retest lifecycle: FIXED/RETEST states, SLA aging", "manual tracker, graph-native"),
    ("rtools-exec-brief", "executive brief generator: business-impact narrative from graph + findings", "manual exec summaries, assisted"),
    ("rtools-kb", "engagement knowledge base: techniques that worked, per-client environment facts", "manual wiki, structured"),
    ("rtools-handoff", "session handoff pack: context.rtools + deltas + next-actions, signed", "manual handoffs, packaged"),
    ("rtools-timeline", "engagement timeline: every tool run/finding/decision as chronological ledger", "manual engagement logs, automatic"),
    ("rtools-playbook-run", "playbook executor: declared methodology chains (e.g., casino money-path) as guided runs", "manual playbooks, executable"),
    ("rtools-llm-context", "LLM context compiler: the one-command \"give the model everything it needs\" pack", "novel class"),
];
