# rtools reference — 00: architecture

The rtools contract: the graph model every tool reads and writes, and the
JSONL op envelope every tool emits. `rtools-core` owns the canonical enums; a
spec may propose a NEW kind, flagged `[+kind:name]`, queued for an
rtools-core enum bump. This page mirrors `crates/rtools-core/src/model.rs`.

## The graph model

Tools do not print text: they emit graph ops to stdout, and the graph —
nodes, edges, findings — is the product. Everything else (reports, queries,
monitors) reads the same graph.

### Node kinds (canonical, snake_case on the wire)

`engagement`, `host`, `ip`, `service`, `endpoint`, `param`, `credential`,
`finding`, `evidence`, `hypothesis`, `tool`, `datastore`, `actor`, `model`,
`cert`, `wallet`, `game`, `note`.

A node is `{ id, kind, attrs }`; `id` is globally unique within an engagement
(`host:example.com`, `ip:1.2.3.4`, `finding:ENG-42:001`), `attrs` is a string
map of JSON values, empty by default.

### Edge kinds (canonical, snake_case on the wire)

`part_of`, `resolves_to`, `exposes`, `has_endpoint`, `has_param`, `reaches`,
`found_by`, `evidenced_by`, `affects`, `chains_to`, `enables`, `blocks`,
`mentions`, `authenticates`.

An edge is `{ from, to, kind, attrs }`; `from`/`to` name node ids.

### Findings

A finding is `{ id, title, severity?, evidence?, attrs }`. By the evidence
law a finding carries an `evidence` node id linked via `evidenced_by` — a
finding without evidence is not a finding.

## The JSONL op envelope

One op per line, internally tagged on `"op"`:

```json
{"op":"meta","tool":"rtools-dns","version":"0.1.0","eng":"ENG-42"}
{"op":"node","id":"host:example.com","kind":"host"}
{"op":"edge","from":"host:example.com","to":"ip:93.184.216.34","kind":"resolves_to"}
{"op":"finding","id":"finding:ENG-42:001","title":"subdomain takeover","severity":"high","evidence":"evidence:..."}
{"op":"rtools","action":"engagement.create","eng":"ENG-42"}
```

* `meta` — opens a fragment stream: tool, version, engagement (the
  engagement the following `node`/`edge`/`finding` ops belong to), optional
  timestamp.
* `node` / `edge` / `finding` — the graph ops above.
* `rtools` — the suite-level op (engagement creation, tool registration and
  similar), `{ action, eng, attrs }`.

A no-args invocation emits a valid op stream too — a usage note is a graph op
(a `note` node), never plain text, a panic, an empty stream or a foreign
meta. The degradation sweep (`cargo test -p rtools --test sweep`) and the
full argument sweep (`cargo test -p rtools --test sweep_full -- --ignored`)
lock that in; the contract tests (`rtools/tests/contract.rs`) lock ingest
dedup, the evidence law at `emit_finding`/ingest/merge, graph export
round-trips and enum strictness.

## Laws

Authorized testing only · evidence or it didn't happen · minimal impact ·
graph-native output · pure Rust (no shell-outs to nmap/sqlmap/anything).
