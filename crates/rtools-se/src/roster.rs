//! Generated roster for Social Engineering & Physical (CAT 21 — 20 tools, prefix `se-`).

pub static TOOLS: &[(&str, &str, &str)] = &[
    ("se-campaign", "phishing campaign manager: templates, scheduling, tracking, metrics", "GoPhish + King Phisher (capability core), Rust"),
    ("se-mail-forge", "email template/infra builder for simulations: SPF/DKIM-correct own domains", "manual + GoPhish infra"),
    ("se-landing-lab", "landing-page builder for credential-awareness simulation: lookalike login, no real credential storage", "manual + evilginx (awareness subset), self-built"),
    ("se-qr-campaign", "QR-phishing (quishing) simulation: poster/email QR to awareness pages", "manual"),
    ("se-smishing-sim", "SMS-channel simulation via owned gateway numbers", "manual + API gateways"),
    ("se-vishing-script", "vishing exercise toolkit: scripts, call logs, outcome coding (consented programs)", "manual methodology, structured"),
    ("se-report-metrics", "simulation analytics: click/submit rates, repeat-offender curves, department breakdowns", "GoPhish reports, graph-native"),
    ("se-awareness-content", "micro-training generator: just-in-time education pages per failure type", "manual"),
    ("se-target-profile", "consented-target profiling: public footprint summary for realistic simulation", "manual OSINT (rc tools), simulation-focused"),
    ("se-org-culture-intel", "org communication-style analysis: how internal mail looks (from public sources)", "manual"),
    ("se-exec-exposure", "executive exposure assessment: how phishable does leadership look publicly (defensive)", "manual"),
    ("se-pretext-doc", "pretext documentation & approval workflow: every scenario has sign-off", "manual process, tooled"),
    ("se-breach-persona-check", "are target emails in stealer logs/breaches (simulation-priority input)", "rc-breachcheck data, simulation lens"),
    ("se-physical-survey", "pre-assessment site survey toolkit: entry points, camera coverage, badge types (observed, authorized)", "manual checklist, structured"),
    ("se-badge-audit", "badge-system review: card tech in use, reader posture (with wf-rfid tools)", "manual + proxmark (audit)"),
    ("se-tailgate-test", "tailgating/entry-control testing (authorized attempts, documented)", "manual methodology"),
    ("se-lock-audit", "physical lock posture review: types, keying, bypass difficulty class (non-destructive review)", "manual"),
    ("se-drop-usb-lab", "USB-drop simulation: tracked benign devices (consent program)", "manual + RubberDucky-class (benign firmware)"),
    ("se-camera-coverage", "camera/alarm coverage mapping review (authorized walkthrough)", "manual"),
    ("se-visitor-proc-audit", "visitor-management process review: sign-in, escort, badge return", "manual checklist"),
];
