#!/usr/bin/env python3
"""Extract model triples from the consolidated crates/server/src/provider.rs."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROVIDER_SOURCE = ROOT / "crates/server/src/provider.rs"

def parse_model_blocks(text):
    """Yield argument-lists of every model!( ... ) call, brace/paren balanced."""
    out = []
    i = 0
    while True:
        start = text.find("model!(", i)
        if start == -1:
            break
        j = start + len("model!(")
        depth = 1
        while j < len(text) and depth:
            c = text[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            j += 1
        block = text[start + len("model!(") : j - 1]
        out.append(block)
        i = j
    return out

def split_args(block):
    """Split a macro argument list on top-level commas (respecting nesting/strings)."""
    args, depth, cur, in_str, esc = [], 0, "", False, False
    for c in block:
        if in_str:
            cur += c
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            continue
        if c == '"':
            in_str = True
            cur += c
        elif c in "([<":
            depth += 1
            cur += c
        elif c in ")]>":
            depth -= 1
            cur += c
        elif c == "," and depth == 0:
            args.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        args.append(cur.strip())
    return args

def unquote(s):
    s = s.strip()
    if s.startswith('"') and s.endswith('"'):
        return s[1:-1]
    return s

def inline_provider_modules(text):
    """Yield (module_name, body) for top-level inline `mod name { ... }` catalog blocks."""
    for m in re.finditer(r"(?m)^mod ([a-z0-9_]+) \{", text):
        start = m.end()
        depth, in_str, esc = 1, False, False
        i = start
        while i < len(text) and depth:
            ch = text[i]
            if in_str:
                if esc: esc = False
                elif ch == "\\": esc = True
                elif ch == '"': in_str = False
            else:
                if ch == '"': in_str = True
                elif ch == "{": depth += 1
                elif ch == "}": depth -= 1
            i += 1
        yield m.group(1), text[start:i-1]

triples = []
parse_failures = 0
source_text = PROVIDER_SOURCE.read_text(encoding="utf-8")
catalog_source = source_text.split("pub static SPECS", 1)[0]
modules = list(inline_provider_modules(catalog_source))
for mod_name, text in modules:
    id_match = re.search(r'id:\s*"([^"]+)"', text)
    provider = id_match.group(1) if id_match else mod_name
    for block in parse_model_blocks(text):
        args = split_args(block)
        if len(args) < 4:
            parse_failures += 1
            continue
        mid, name, ctx, out = unquote(args[0]), unquote(args[1]), args[2].strip(), args[3].strip()
        if not re.fullmatch(r"[0-9_]+\.0", ctx):
            triples.append({"provider": provider, "id": mid, "name": name, "context_raw": ctx})
            continue
        triples.append({"provider": provider, "id": mid, "name": name, "context": float(ctx)})

out_path = Path(__file__).resolve().parent / "provider_models.json"
out_path.write_text(json.dumps(triples, indent=1), encoding="utf-8")
print(f"providers scanned: {len(modules)}")
print(f"model entries: {len(triples)} (non-literal context: {parse_failures})")
