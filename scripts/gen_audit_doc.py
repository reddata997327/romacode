#!/usr/bin/env python3
"""Generates AUDIT-RUST-PORT.md at the workspace root from the per-file
STATUS headers the engine crates carry (the doc crates/roma/lib.rs points at)."""
import re
from pathlib import Path
from collections import defaultdict

ROOT = Path("/home/z/my-project/romacode/romacode")
CRATES = ["roma", "archivestore", "chatbridge", "config", "db", "egress", "enrich",
          "evidence", "ghidra", "guard", "intercept", "knowledge", "llmpool", "llmrec",
          "mcphttp", "notify", "report", "sandbox", "sidequestion", "traffic"]

STATUS_RE = re.compile(r"^\s*//\s*STATUS:\s*(.+?)\s*$")
buckets = {"real implementation": [], "partial implementation": [], "typed port": [], "other": []}
per_crate = defaultdict(lambda: defaultdict(list))

for crate in CRATES:
    cdir = ROOT / "crates" / crate
    if not cdir.exists():
        continue
    for f in sorted(cdir.rglob("*.rs")):
        text = f.read_text(errors="replace")
        status = None
        for line in text.splitlines()[:12]:
            m = STATUS_RE.match(line)
            if m:
                status = m.group(1)
                break
        if status is None:
            continue
        low = status.lower()
        if low.startswith("real implementation"):
            key = "real implementation"
        elif low.startswith("partial implementation"):
            key = "partial implementation"
        elif low.startswith("typed port"):
            key = "typed port"
        else:
            key = "other"
        note = status[len(key):].strip(" -:")
        rel = f"{crate}/" + str(f.relative_to(cdir))
        buckets[key].append((rel, note if key != "other" else status))
        per_crate[crate][key].append((rel, note))

out = []
out.append("# AUDIT-RUST-PORT.md — the Rust port's per-file status map\n")
out.append("Every module file of the Roma engine crates carries a `// STATUS:` header —")
out.append("`real implementation`, `partial implementation` (its body names what is")
out.append("simplified, next to `see Go source` notes), or `typed port` (types and")
out.append("signatures mirror the Go file; the runtime behavior lives in the crate's")
out.append("shared helpers). This map is generated from those headers; regenerate it")
out.append("with `scripts/gen_audit_doc.py` and commit the result.\n")

total = sum(len(v) for v in buckets.values())
out.append(f"**Totals: {total} status-bearing files — "
           f"{len(buckets['real implementation'])} real implementation, "
           f"{len(buckets['partial implementation'])} partial implementation, "
           f"{len(buckets['typed port'])} typed port"
           + (f", {len(buckets['other'])} other" if buckets['other'] else "")
           + ".**\n")

out.append("## Per crate\n")
out.append("| crate | files | real | partial | typed port |")
out.append("|---|---|---|---|---|")
for crate in CRATES:
    counts = per_crate.get(crate)
    if not counts:
        continue
    total_c = sum(len(v) for v in counts.values())
    out.append(f"| `{crate}` | {total_c} | {len(counts.get('real implementation', []))} | "
               f"{len(counts.get('partial implementation', []))} | {len(counts.get('typed port', []))} |")
out.append("")

for key, title in [("real implementation", "Real implementation"),
                   ("partial implementation", "Partial implementation (what is simplified is named in the body)"),
                   ("typed port", "Typed port")]:
    rows = buckets[key]
    if not rows:
        continue
    out.append(f"## {title} ({len(rows)})\n")
    for rel, note in rows:
        suffix = f" — {note}" if note and note != "." else ""
        out.append(f"* `{rel}`{suffix}")
    out.append("")
(ROOT / "AUDIT-RUST-PORT.md").write_text("\n".join(out))
print("wrote AUDIT-RUST-PORT.md:", len(buckets['real implementation']), "real,",
      len(buckets['partial implementation']), "partial,", len(buckets['typed port']), "typed")
