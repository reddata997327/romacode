#!/usr/bin/env python3
"""Summarize consolidated provider.rs without recreating per-provider .rs or .md files.
Writes the optional combined reference crates/server/PROVIDER-CATALOG.md only when invoked.
"""
import re
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
text = (ROOT / "crates/server/src/provider.rs").read_text()
specs = re.findall(r'pub const SPEC:\s*Spec\s*=\s*Spec\s*\{(.*?)\n\s*\};', text, re.S)
lines = ["# Built-in provider catalog", "", f"Source of truth: `crates/server/src/provider.rs` ({len(specs)} inline specs).", "", "| id | protocol | base URL | env keys |", "|---|---|---|---|"]
for body in specs:
    def grab(k):
        m = re.search(rf"{k}:\s*([^,\n]+)", body)
        return m.group(1).strip() if m else ""
    lines.append(f"| {grab('id').strip(chr(34))} | {grab('kind')} | {grab('base')} | {grab('env')} |")
out = ROOT / "crates/server/PROVIDER-CATALOG.md"
out.write_text("\n".join(lines) + "\n")
print(f"wrote one combined catalog: {out}")
