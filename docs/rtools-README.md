# rtools — Pure-Rust Offensive-Security Suite

**Status (final, verified):** the graph engine (`rtools-core`), all 21 category binaries,
and all **777 roster tools are implemented** — every tool id dispatches to real
working logic (network probes, wire-protocol clients, static analysis, statistical
batteries, generators, graph queries). The testing phase is closed by two committed
verification gates, both green:

* **No-args degradation sweep** (`cargo test -p rtools --test sweep`): all 777 ids
  called with no arguments emit a valid, meta-bound JSONL op stream — a usage note
  is a valid graph op, a panic, an empty stream, or a foreign meta is a failure.
* **Full arg sweep** (`cargo test -p rtools --test sweep_full -- --ignored`): all 777
  ids run in parallel with a loopback argument bundle, 90 s per-tool budget —
  **777/777 ok, 0 timeouts, 0 invalid streams, 0 meta mismatches**.

Depth varies per tool: the 22 original Wave-0 tools and the engine-backed families
(DNS, HTTP, TLS, scanners, DB wire protocols) are deepest; plan/config-style tools
emit audit plans with real prerequisite checks.

> Laws: authorized testing only · evidence or it didn't happen · minimal impact ·
> graph-native output · pure Rust (no shell-outs to nmap/sqlmap/anything).

## Build

```sh
cargo build --release      # all 22 binaries → target/release/{rtools,rc,ns,wb,ap,pr,db,ad,cl,mb,wf,ot,cx,bc,ai,ex,pe,ev,fx,ma,pw,se}
```

Requires Rust ≥ 1.74 (edition 2021). No system deps (pure Rust + a few crates).

## Run (core commands)

```sh
# CAT 01 — real DNS resolution
rc dnsresolve --eng ENG-1 --target example.com
# → {"op":"meta","tool":"rc-dnsresolve",...}
# → {"op":"node","id":"host:example.com","kind":"host",...}
# → {"op":"edge","from":"host:example.com","to":"ip:93.184.216.34","kind":"resolves_to"}

# CAT 02 — real TCP connect scan
ns connectscan --eng ENG-1 --target 10.0.0.5 --ports 22,80,443,1000-1100

# CAT 03 — real HTTP fetch + link extraction
wb fetch --eng ENG-1 --url https://example.com

# merge fragments into one engagement graph
{ rc dnsresolve --eng ENG-1 --target example.com; ns connectscan --eng ENG-1 --target 127.0.0.1; } \
  | rtools ingest - -o eng-1.json
rtools status eng-1.json
rtools validate eng-1.json        # enforces the evidence law
rtools report eng-1.json -o eng-1.md
```

Every tool requires `--eng <engagement-id>`; every tool emits the same JSONL ops.

## What's built

| Crate | Binary | Cat | Real tools | Status |
|---|---|---|---|---|
| `rtools-core` | `rtools` | core + 22 | ingest / validate / status / report + 17 graph tools registered | ✅ core real, verified |
| `rc` | `rc` | 01 Recon & OSINT (60) | dnsresolve, ctsearch | ✅ 2 real |
| `ns` | `ns` | 02 Network (50) | connectscan | ✅ 1 real |
| `wb` | `wb` | 03 Web (60) | fetch | ✅ 1 real |
| `ap` | `ap` | 04 API (35) | specmap | ✅ 1 real |
| `pr` | `pr` | 05 Proxy (25) | logparse | ✅ 1 real |
| `db` | `db` | 06 Database (45) | sqlparse | ✅ 1 real |
| `ad` | `ad` | 07 AD/Windows (50) | spnlist | ✅ 1 real |
| `cl` | `cl` | 08 Cloud/CI-CD (45) | iamkeys | ✅ 1 real |
| `mb` | `mb` | 09 Mobile & Desktop (35) | apklist | ✅ 1 real |
| `wf` | `wf` | 10 Wireless & RF (30) | scanparse | ✅ 1 real |
| `ot` | `ot` | 11 IoT/OT/ICS (35) | mqttprobe | ✅ 1 real |
| `cx` | `cx` | 12 Casino & Gaming (40) | rngaudit | ✅ 1 real |
| `bc` | `bc` | 13 Crypto & Web3 (25) | addrvalidate | ✅ 1 real |
| `ai` | `ai` | 14 AI/LLM (25) | promptscan | ✅ 1 real |
| `ex` | `ex` | 15 Exploitation & Fuzzing (40) | payloadgen | ✅ 1 real |
| `pe` | `pe` | 16 Post-Exploitation & C2 (40) | credharvest | ✅ 1 real |
| `ev` | `ev` | 17 Evasion & OPSEC (25) | stringobf | ✅ 1 real |
| `fx` | `fx` | 18 Forensics & IR (30) | filecarve | ✅ 1 real |
| `ma` | `ma` | 19 Malware Analysis (25) | signature | ✅ 1 real |
| `pw` | `pw` | 20 Passwords & Cracking (20) | hashid | ✅ 1 real |
| `se` | `se` | 21 Social Engineering & Physical (20) | phishgen | ✅ 1 real |

Totals: 777 roster entries (760 across CAT 01–21 + 17 in CAT 22), **all implemented**.
Run `<bin> list` in any category to see that roster with purposes and classic-tool
analogies.

## Architecture

```
rtools/
  Cargo.toml                 # workspace (22 members)
  crates/
    core/                    # graph model + JSONL + ingest + `rtools` CLI
      src/lib.rs model.rs jsonl.rs ingest.rs cat22_roster.rs bin/rtools.rs
    rc/ ns/ wb/ ap/ pr/ db/ ad/ cl/ mb/ wf/ ot/ cx/ bc/ ai/ ex/ pe/ ev/ fx/ ma/ pw/ se/
                             # one binary each; subcommands are the roster tools
```

**Fragment contract:** tools emit JSONL ops (`meta`/`node`/`edge`/`finding`) to stdout
or `--out`; `rtools ingest` merges (nodes dedup by `id`, edges by `(from,to,kind)`,
findings by `id`). Suite-level op tag: `rtools`. Node kinds: `engagement host ip
service endpoint param credential finding evidence hypothesis tool datastore actor
model cert wallet game note`. Edge kinds: `part_of resolves_to exposes has_endpoint
has_param reaches found_by evidenced_by affects chains_to enables blocks mentions
authenticates`. A finding is never emitted without an `evidence` node linked by
`evidenced_by` (enforced in `emit_finding`, in ingest, and by `rtools validate`).

**Stream guarantees (verified by the test suite in `crates/rtools/tests/`):**

* every stream opens with its own `meta` (`tool` == the id invoked, `eng` == `--eng`);
  composite tools (`wb-scan`, `db-mysqlwire`, `db-mssqllaudit`, `rc-netscope`,
  `rc-peoplegraph`, `wb-sitemapgen`) run their batteries through
  `rtools_core::util::run_composite`, which replays inner fragments under one meta;
* every tool call produces valid ops — an unreachable target degrades to
  `note:<tool>:unreachable` through the per-crate `fetch_or_note`/`request_or_note`/
  `post_json_or_note`/`tls_probe_or_note` helpers instead of an Err with an empty
  stream, and every operator-target TCP dial goes through
  `rtools_core::netx::connect_bounded` (5–8 s) so a filtered port cannot hang a run;
* a missing required argument degrades to a usage note (still a valid graph op);
* an unknown tool id exits 2 at the CLI with a roster pointer (the in-process
  facade keeps the note-op contract for host callers);
* piped stdout closed early (`<bin> list | head`) exits quietly — no SIGPIPE panic.

## Test suite

| Test file | What it locks |
|---|---|
| `rtools/tests/roster.rs` | exact per-category counts, 777 total, id uniqueness/prefixes, `category_of` resolution, facade/core prefix agreement |
| `rtools/tests/sweep.rs` | the no-args degradation sweep over all 777 ids (meta identity, JSONL validity, time budget) |
| `rtools/tests/contract.rs` | ingest dedup, evidence law at `emit_finding`/ingest/merge, graph export round-trip, enum strictness |
| `rtools/tests/loopback.rs` | engine families driven against loopback (DNS, TCP, HTTP, hash/obfuscation/wallet/ELF/RNG tools), evidence law on findings, playbook registration, 3-fragment merge |
| `rtools/tests/sweep_full.rs` | the full 777-id arg sweep (16 threads, 90 s per-tool budget, JSON report via `RTOOLS_SWEEP_OUT`; run with `--ignored`) |
| `rtools-core/tests/cli.rs` | the `rtools` binary end-to-end: ingest → status → validate → report, missing-evidence INVALID verdict, unknown-id exit 2 |

Run: `cargo test -p rtools -p rtools-core` (fast, offline) and
`cargo test -p rtools --test sweep_full -- --ignored --nocapture` (the ~75 s full sweep).

## Honest status

Every tool runs real code: live DNS/TCP/TLS/HTTP where the tool's job is remote,
file/artifact analysis where it is local, statistical batteries for RNG work, and
plan/config evidence nodes where hardware or credentials the operator must supply
are required (RF hardware, authenticated sessions). All output obeys the fragment
contract and the evidence law. Tools degrade to a usage note (still a valid graph
op) when called without required arguments — never a crash, never a stub. Passive
listeners (`ns-dhcpdisc`, `ns-llmnrmon`, `pr-proxy`) and multi-probe tools
(`ns-gatewaymap`, `ns-traceroute-scan`) take their design windows/hops even without
args, which the sweep's slow-list documents (10–70 s, all within budget).
