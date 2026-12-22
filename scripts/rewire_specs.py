#!/usr/bin/env python3
"""Rewire every templated stub tool onto its generated `specx` Spec.

For each function in `tools_<cat>.rs` that is a templated stub (audit-plan note
or directory-walk secret scan), the body is replaced by a single call:

    rtools_core::specx::run(&crate::specs_<cat>::<FN>, eng, out, rest)

so the tool now measures a real artifact / probes a real prerequisite instead of
emitting a template. Regenerate after `scripts/gen_specs.py`.
"""

import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def is_templated(body: str) -> bool:
    return "audit-plan" in body or "walk_files(std::path::Path::new(&path)" in body or "written_to" in body


def body_end(src: str, start: int) -> int:
    """Index just past the closing brace of a fn body starting at `start` (the '{')."""
    depth = 0
    i = start
    while i < len(src):
        c = src[i]
        if c == '"':
            i += 1
            while i < len(src):
                if src[i] == "\\":
                    i += 2
                    continue
                if src[i] == '"':
                    break
                i += 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced braces")


SIG = re.compile(r"\npub fn (\w+)\(eng: &str, out: &Option<String>, rest: &\[String\]\) -> io::Result<\(\)> \{")

total = 0
for cr in sorted(
    d.replace("rtools-", "")
    for d in os.listdir(f"{ROOT}/crates")
    if d.startswith("rtools-") and os.path.exists(f"{ROOT}/crates/{d}/src/tools_{d.replace('rtools-','')}.rs")
):
    path = f"{ROOT}/crates/rtools-{cr}/src/tools_{cr}.rs"
    spec_path = f"{ROOT}/crates/rtools-{cr}/src/specs_{cr}.rs"
    if not os.path.exists(spec_path):
        continue
    src = open(path).read()
    specs = open(spec_path).read()
    names = set(re.findall(r"pub static (\w+): Spec", specs))
    out = src
    rewired = 0
    while True:
        m = None
        for mm in SIG.finditer(out):
            fn = mm.group(1)
            b0 = mm.end() - 1
            b1 = body_end(out, b0)
            if is_templated(out[b0:b1]) and fn.upper() in names:
                m = (mm, fn, b0, b1)
                break
        if not m:
            break
        mm, fn, b0, b1 = m
        new_body = (
            "{\n"
            f"    rtools_core::specx::run(&crate::specs_{cr}::{fn.upper()}, eng, out, rest)\n"
            "}"
        )
        out = out[:b0] + new_body + out[b1:]
        rewired += 1
    if rewired:
        open(path, "w").write(out)
        print(f"{cr}: rewired {rewired} tools onto specx")
        total += rewired
print("total rewired", total)
