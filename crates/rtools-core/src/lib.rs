//! rtools-core — the graph model, JSONL fragment contract, ingest engine, and
//! the shared tool engines (DNS, HTTP, TCP, TLS, text, parsers, stats, graph
//! queries) for rtools.
//!
//! Every rtools tool emits JSONL ops (`meta` / `node` / `edge` / `finding`) to
//! stdout or a file; `rtools ingest` merges fragments into one engagement graph.
//! A finding is never emitted without an accompanying `evidence` node linked by
//! `evidenced_by` (see [`crate::jsonl::emit_finding`]).

pub mod artx;
pub mod capture;
pub mod cat22_impl;
pub mod cat22_roster;
pub mod dnsx;
pub mod graphx;
pub mod httpx;
pub mod ingest;
pub mod jsonl;
pub mod model;
pub mod netx;
pub mod parsex;
pub mod scanx;
pub mod specx;
pub mod statx;
pub mod textx;
pub mod tlsx;
pub mod util;

pub use ingest::{Graph, IngestError};
pub use jsonl::{emit_edge, emit_finding, emit_meta, emit_node, endpoint_id, host_id, ip_id, write_op};
pub use model::{Edge, EdgeKind, Finding, Node, NodeKind, Op};
pub use util::{arg, arg_multi, arg_pos, emit_note, open_out, usage, SUITE_VERSION};
