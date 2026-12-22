#!/usr/bin/env python3
"""Regenerate the single crates/server/src/models.rs file from provider_models.json.
Never recreates the removed per-window src/models/ directory.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates/server/src/models.rs"
BUCKETS = [
    (10_000_000, "m10m", "10M"), (4_194_304, "m4m", "4M"), (1_048_576, "m1m", "1M"),
    (500_000, "k500", "500K"), (400_000, "k400", "400K"), (262_144, "k260", "260K"),
    (204_800, "k200", "200K"), (163_840, "k156", "156K"), (131_072, "k131", "131K"),
    (128_000, "k128", "128K"), (100_000, "k100", "100K"), (65_536, "k64", "64K"),
    (32_768, "k32", "32K"), (16_384, "k16", "16K"), (8_192, "k8", "8K"), (4_096, "k4", "4K"),
]
def rs(s): return json.dumps(s, ensure_ascii=False)
rows = json.loads((ROOT / "scripts/provider_models.json").read_text())
assigned = {b[0]: [] for b in BUCKETS}
for m in rows:
    window = m.get("context")
    if not isinstance(window, (int, float)) or window <= 0: continue
    best = min(BUCKETS, key=lambda b: abs(window - b[0]) / b[0])[0]
    assigned[best].append((m["provider"], m["id"], int(window)))
lines = ["//! Generated single-file context-window catalog. Do not split into per-bucket files.", "", "pub type Row = (&'static str, &'static str, u64);", ""]
for window, mod, label in BUCKETS:
    values = sorted(set(assigned[window]))
    lines += [f"pub mod {mod} {{", f"    pub const WINDOW: u64 = {window};", f"    pub const LABEL: &str = {rs(label)};", "    pub const MODELS: &[(&str, &str, u64)] = &["]
    lines += [f'        ({rs(p)}, {rs(i)}, {w}),' for p, i, w in values]
    lines += ["    ];", "}", ""]
lines.append("pub const BUCKETS: &[Bucket] = &[")
lines += [f"    Bucket {{ window: {mod}::WINDOW, label: {mod}::LABEL, models: {mod}::MODELS }}," for _, mod, _ in BUCKETS]
lines += ["];"]
lines.append("""
pub struct Bucket { pub window: u64, pub label: &'static str, pub models: &'static [Row] }
pub const MODEL_COUNT: usize = BUCKETS.len(); // row count computed below
pub fn window_for(provider: &str, id: &str) -> Option<f64> {
    let mut across: Option<f64> = None;
    for bucket in BUCKETS { for (rp, rid, rw) in bucket.models {
        if rid.eq_ignore_ascii_case(id) {
            if rp.eq_ignore_ascii_case(provider) { return Some(*rw as f64); }
            across = Some(across.map_or(*rw as f64, |old| old.max(*rw as f64)));
        }
    }}
    across
}
pub fn bucket_label(window: f64) -> &'static str {
    if window <= 0.0 { return "?"; }
    BUCKETS.iter().min_by(|a, b| (window - a.window as f64).abs().total_cmp(&(window - b.window as f64))).map(|b| b.label).unwrap_or("?")
}
pub mod context { pub use super::{bucket_label, window_for, Bucket, BUCKETS, MODEL_COUNT}; }
""")
# Replace placeholder MODEL_COUNT with exact const expression
text = "\n".join(lines).replace("pub const MODEL_COUNT: usize = BUCKETS.len(); // row count computed below", "pub const MODEL_COUNT: usize = " + " + ".join(f"{mod}::MODELS.len()" for _, mod, _ in BUCKETS) + ";")
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(text + "\n")
print(f"wrote {OUT}")
