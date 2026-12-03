//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/event.ts`.
//!
//! Original imports:
//!   export * as Event from "./event.js"
//!   import { Schema, SchemaTransformation } from "effect"
//!   import { optional } from "./schema.js"
//!   import { ascending } from "./identifier.js"
//!   import { Location } from "./location.js"
//!   import { statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Identifier primitive (from ./identifier.js, inlined for self-containment)
// ---------------------------------------------------------------------------

const ID_LENGTH: usize = 26;
const ID_CHARS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static ID_STATE: Mutex<(i64, u64)> = Mutex::new((0, 0));

fn create_identifier(descending: bool, timestamp: i64) -> String {
    let mut state = ID_STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if timestamp != state.0 {
        state.0 = timestamp;
        state.1 = 0;
    }
    state.1 += 1;

    // current = timestamp * 0x1000 + counter (BigInt in the original)
    let current: i128 = (timestamp as i128) * 0x1000 + (state.1 as i128);
    let value: i128 = if descending { !current } else { current };

    let mut time = String::with_capacity(12);
    for index in 0..6 {
        let shift = 40 - 8 * index;
        let byte = ((value >> shift) & 0xff) as u8;
        time.push_str(&format!("{:02x}", byte));
    }

    // crypto.getRandomValues stand-in: mix the wall clock and a spin counter.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 ^ d.as_secs())
        .unwrap_or(0);
    let mut random: Vec<u8> = Vec::with_capacity(ID_LENGTH - 12);
    let mut seed = nanos.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) ^ timestamp as u64;
    for _ in 0..(ID_LENGTH - 12) {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        random.push((seed & 0xff) as u8);
    }
    let _ = ID_CHARS;
    let tail: String = random
        .iter()
        .map(|byte| ID_CHARS[(byte % 62) as usize] as char)
        .collect();
    format!("{}{}", time, tail)
}

/// `ascending()` from `./identifier.js`.
pub fn ascending() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    create_identifier(false, timestamp)
}

// ---------------------------------------------------------------------------
// ID / Seq / Version
// ---------------------------------------------------------------------------

/// `Event.ID` - a string starting with `evt_`.
pub type ID = String;

/// `Event.ID.create` static.
pub fn id_create() -> ID {
    format!("evt_{}", ascending())
}

/// Validation sketch: `Event.ID` must start with `evt_`.
pub fn validate_id(value: &str) -> Result<(), String> {
    if value.starts_with("evt_") {
        Ok(())
    } else {
        Err(format!("invalid event id: {value}"))
    }
}

/// `Event.Seq` - position in one aggregate's durable log. Values originate
/// from the durable event envelope and synced markers; `after` cursors accept
/// only values that came from those sources.
pub type Seq = u64;

/// `Event.Version` - durable schema version of one event type, from the event
/// definition that committed it.
pub type Version = u64;

// ---------------------------------------------------------------------------
// Durable envelope and definitions
// ---------------------------------------------------------------------------

/// `DurableEnvelope`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DurableEnvelope {
    pub aggregateID: String,
    pub seq: Seq,
    pub version: Version,
}

/// Durability of a definition.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Durability {
    Durable,
    #[default]
    Ephemeral,
}

/// `DurableDefinition` / `EphemeralDefinition` / `Definition`. Data schemas
/// are erased to an opaque JSON codec in this mirror.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub r#type: String,
    pub durability: Durability,
    /// Set only when `durability == Durable`.
    pub durable: Option<DurableInfo>,
    /// The data schema, erased (opaque JSON document).
    pub data: JsonValue,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DurableInfo {
    pub version: u64,
    pub aggregate: String,
}

/// A committed event payload. Durable events always carry an envelope;
/// ephemeral events never do (mirrors the `Payload` conditional type).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Payload {
    pub id: ID,
    pub r#type: String,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub data: JsonValue,
    pub location: Option<LocationRef>,
    pub metadata: Option<Vec<(String, JsonValue)>>,
    /// Present only for durable events.
    pub durable: Option<DurableEnvelope>,
}

/// `Location.Ref` (from `./location.js`, inlined for self-containment).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationRef {
    pub directory: String,
    pub workspaceID: Option<String>,
}

/// Opaque JSON value.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

// ---------------------------------------------------------------------------
// durable() / ephemeral() builders
// ---------------------------------------------------------------------------

/// Input for `durable` / `ephemeral` event builders.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub r#type: String,
    pub identifier: Option<String>,
    pub durable: Option<DurableInfo>,
    pub schema: JsonValue,
}

/// `durable(input)` - build a durable event definition. The envelope's
/// `version` is pinned to `input.durable.version`.
pub fn durable(input: Input) -> Definition {
    Definition {
        r#type: input.r#type.clone(),
        durability: Durability::Durable,
        durable: input.durable.clone(),
        data: input.schema,
    }
}

/// `ephemeral(input)` - build an ephemeral event definition.
pub fn ephemeral(input: Input) -> Definition {
    Definition {
        r#type: input.r#type,
        durability: Durability::Ephemeral,
        durable: None,
        data: input.schema,
    }
}

// ---------------------------------------------------------------------------
// inventory / latest / versionedType / durableMap
// ---------------------------------------------------------------------------

/// `inventory(...definitions)` - freeze a list of definitions.
pub fn inventory(definitions: Vec<Definition>) -> Vec<Definition> {
    definitions
}

/// `latest(definitions)` - the newest definition per event type. Duplicate
/// definitions with equal durability/version are an error, mirroring the
/// original's `Duplicate latest event definition` throw.
pub fn latest(definitions: &[Definition]) -> Result<Vec<Definition>, String> {
    let mut result: Vec<Definition> = Vec::new();
    for definition in definitions {
        if let Some(existing) = result.iter_mut().find(|d| d.r#type == definition.r#type) {
            match (&definition.durable, &existing.durable) {
                (Some(new), Some(old)) if new.version != old.version => {
                    if new.version > old.version {
                        *existing = definition.clone();
                    }
                }
                _ => {
                    if definition != existing {
                        return Err(format!("Duplicate latest event definition for {}", definition.r#type));
                    }
                }
            }
        } else {
            result.push(definition.clone());
        }
    }
    Ok(result)
}

/// `versionedType(type, version)` - `"{type}.{version}"`.
pub fn versioned_type(r#type: &str, version: u64) -> String {
    format!("{}.{}", r#type, version)
}

/// `durableMap(definitions)` - map from versioned type to durable definition.
/// Duplicate keys are an error, mirroring the original's
/// `Duplicate durable event definition` throw.
pub fn durable_map(definitions: &[Definition]) -> Result<Vec<(String, Definition)>, String> {
    let mut result: Vec<(String, Definition)> = Vec::new();
    for definition in definitions {
        if definition.durability != Durability::Durable {
            continue;
        }
        let durable = match &definition.durable {
            Some(info) => info.clone(),
            None => continue,
        };
        let key = versioned_type(&definition.r#type, durable.version);
        if result.iter().any(|(k, _)| *k == key) {
            return Err(format!("Duplicate durable event definition for {}", key));
        }
        result.push((key, definition.clone()));
    }
    Ok(result)
}
