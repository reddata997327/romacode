//! Graph model: node kinds, edge kinds, and the JSONL op envelope.
//!
//! Kinds are fixed by the rtools contract (see docs/reference/00-architecture.md).
//! A spec may propose a NEW kind, flagged `[+kind:name]` — queued for a rtools-core
//! enum bump. This crate owns the canonical enums.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Canonical node kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Engagement,
    Host,
    Ip,
    Service,
    Endpoint,
    Param,
    Credential,
    Finding,
    Evidence,
    Hypothesis,
    Tool,
    Datastore,
    Actor,
    Model,
    Cert,
    Wallet,
    Game,
    Note,
}

impl NodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            NodeKind::Engagement => "engagement",
            NodeKind::Host => "host",
            NodeKind::Ip => "ip",
            NodeKind::Service => "service",
            NodeKind::Endpoint => "endpoint",
            NodeKind::Param => "param",
            NodeKind::Credential => "credential",
            NodeKind::Finding => "finding",
            NodeKind::Evidence => "evidence",
            NodeKind::Hypothesis => "hypothesis",
            NodeKind::Tool => "tool",
            NodeKind::Datastore => "datastore",
            NodeKind::Actor => "actor",
            NodeKind::Model => "model",
            NodeKind::Cert => "cert",
            NodeKind::Wallet => "wallet",
            NodeKind::Game => "game",
            NodeKind::Note => "note",
        }
    }
}

/// Canonical edge kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    PartOf,
    ResolvesTo,
    Exposes,
    HasEndpoint,
    HasParam,
    Reaches,
    FoundBy,
    EvidencedBy,
    Affects,
    ChainsTo,
    Enables,
    Blocks,
    Mentions,
    Authenticates,
}

impl EdgeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            EdgeKind::PartOf => "part_of",
            EdgeKind::ResolvesTo => "resolves_to",
            EdgeKind::Exposes => "exposes",
            EdgeKind::HasEndpoint => "has_endpoint",
            EdgeKind::HasParam => "has_param",
            EdgeKind::Reaches => "reaches",
            EdgeKind::FoundBy => "found_by",
            EdgeKind::EvidencedBy => "evidenced_by",
            EdgeKind::Affects => "affects",
            EdgeKind::ChainsTo => "chains_to",
            EdgeKind::Enables => "enables",
            EdgeKind::Blocks => "blocks",
            EdgeKind::Mentions => "mentions",
            EdgeKind::Authenticates => "authenticates",
        }
    }
}

pub type Attrs = BTreeMap<String, serde_json::Value>;

/// A graph node. `id` is globally unique within an engagement
/// (e.g. `host:example.com`, `ip:1.2.3.4`, `finding:ENG-42:001`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    #[serde(default, skip_serializing_if = "Attrs::is_empty")]
    pub attrs: Attrs,
}

/// A directed edge between two node ids.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    #[serde(default, skip_serializing_if = "Attrs::is_empty")]
    pub attrs: Attrs,
}

/// A finding. By law it carries an `evidence` node id linked via `evidenced_by`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// Evidence node id backing this finding (required by the evidence law).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    #[serde(default, skip_serializing_if = "Attrs::is_empty")]
    pub attrs: Attrs,
}

/// The JSONL op envelope. One line per op. `op` discriminates the rest.
///
/// Serialization is internally tagged on `"op"`, so each line looks like:
/// `{"op":"node","id":"host:example.com","kind":"host"}`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    Meta {
        tool: String,
        version: String,
        eng: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ts: Option<String>,
    },
    Node {
        id: String,
        kind: NodeKind,
        #[serde(default, skip_serializing_if = "Attrs::is_empty")]
        attrs: Attrs,
    },
    Edge {
        from: String,
        to: String,
        kind: EdgeKind,
        #[serde(default, skip_serializing_if = "Attrs::is_empty")]
        attrs: Attrs,
    },
    Finding {
        id: String,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        severity: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evidence: Option<String>,
        #[serde(default, skip_serializing_if = "Attrs::is_empty")]
        attrs: Attrs,
    },
    /// Suite-level op (engagement creation, tool registration, etc.).
    Rtools {
        action: String,
        eng: String,
        #[serde(default, skip_serializing_if = "Attrs::is_empty")]
        attrs: Attrs,
    },
}

impl Op {
    pub fn eng(&self) -> &str {
        match self {
            Op::Meta { eng, .. } | Op::Rtools { eng, .. } => eng,
            // Node/Edge/Finding belong to the engagement declared by the
            // preceding `meta` op in the same fragment stream.
            Op::Node { .. } | Op::Edge { .. } | Op::Finding { .. } => "",
        }
    }
}
