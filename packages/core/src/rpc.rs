//! Rust counterpart of the TypeScript module `romacode/packages/core/src/rpc.ts`.
//!
//! A request/response layer over the bus: plugins register domains (a set of
//! methods plus events), peers call methods with schema-checked inputs and
//! outputs, and declared errors travel as typed failures. The mirror keeps
//! the registry, the method dispatch contract and the failure taxonomy;
//! wire-format schema validation is a `validate`-style sketch.
//!
//! Original imports:
//!   import { define } from "@romacode/schema/rpc"
//!   import type { Definition, EventPayload, Failure } from "@romacode/schema/rpc"
//!   import type { RpcClient, RpcDomain, RpcHandlers } from "@romacode/plugin/effect/rpc"
//!   import type { Rpc } from "@romacode/schema/rpc"
//!   import { Event } from "@romacode/schema/event"
//!   import type { Tool } from "@romacode/schema/tool"
//!   import type { StandardSchemaV1 } from "@standard-schema/spec"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Context, Deferred, Effect, JsonSchema, Layer, Schema, SchemaRepresentation, Stream } from "effect"
//!   import { Bus } from "./bus.js"
//!   import { Location } from "./location.js"
//!   import { optional, statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// RPC domain identifier (TypeScript: `Rpc.Definition["id"]`).
pub type RpcID = String;

/// Standard failure kinds the transport answers with
/// (TypeScript: `Rpc.SystemError` codes).
pub const FAILURE_UNAVAILABLE: &str = "rpc.unavailable";
pub const FAILURE_METHOD_NOT_FOUND: &str = "rpc.method_not_found";
pub const FAILURE_INVALID_INPUT: &str = "rpc.invalid_input";
pub const FAILURE_INVALID_OUTPUT: &str = "rpc.invalid_output";
pub const FAILURE_INTERNAL: &str = "rpc.internal";

/// A declared failure (TypeScript: `Rpc.Failure`).
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    pub kind: String,
    pub message: String,
    pub data: Option<String>,
}

impl Failure {
    pub fn new(kind: &str, message: impl Into<String>) -> Failure {
        Failure {
            kind: kind.to_string(),
            message: message.into(),
            data: None,
        }
    }

    pub fn with_data(kind: &str, message: impl Into<String>, data: String) -> Failure {
        Failure {
            kind: kind.to_string(),
            message: message.into(),
            data: Some(data),
        }
    }
}

/// A method's schema contract (TypeScript: `Rpc.Method`). Schemas are carried
/// as JSON Schema strings; validation is sketched by `validate`.
#[derive(Debug, Clone, Default)]
pub struct Method {
    pub name: String,
    pub input: String,
    pub output: String,
    /// Declared error types and their payload schemas.
    pub errors: BTreeMap<String, String>,
}

/// An event definition (TypeScript: `Rpc.EventDefinition`).
#[derive(Debug, Clone, Default)]
pub struct EventDefinition {
    pub name: String,
    pub schema: String,
}

/// A registered RPC domain (TypeScript: `Rpc.Definition`).
#[derive(Debug, Clone, Default)]
pub struct Definition {
    pub id: RpcID,
    pub methods: BTreeMap<String, Method>,
    pub events: BTreeMap<String, EventDefinition>,
}

/// Builds a definition (TypeScript: `define`).
pub fn define(id: &str) -> Definition {
    Definition {
        id: id.to_string(),
        methods: BTreeMap::new(),
        events: BTreeMap::new(),
    }
}

/// The event type a domain event publishes under
/// (TypeScript: `eventType`): `rpc.<domain>.<event>`.
pub fn eventType(definition: &Definition, name: &str) -> String {
    format!("rpc.{}.{}", definition.id, name)
}

/// Validation sketch in place of the zod/effect schema decoders
/// (TypeScript: `parse`). A JSON Schema string is "validated" by the rules
/// the transport enforces: inputs must be JSON objects.
pub fn validate(schema: &str, value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("empty payload".to_string());
    }
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err("payload must be a JSON object".to_string());
    }
    Ok(trimmed.to_string())
}

/// An error a handler declared (TypeScript: `DeclaredError`).
#[derive(Debug, Clone, PartialEq)]
pub struct DeclaredError {
    pub kind: String,
    pub message: String,
    pub data: Option<String>,
}

/// The result of a method invocation.
pub type HandlerResult = Result<String, DeclaredError>;

/// A method handler (TypeScript: the handlers record). Input is the validated
/// payload string; output is the response payload string.
pub type Handler = Arc<dyn Fn(&str) -> HandlerResult + Send + Sync>;

/// One registration of a domain (TypeScript: the `registrations` entries).
#[derive(Clone)]
pub struct Registration {
    /// Identity token used by the dispose closure to find this entry.
    pub marker: Arc<()>,
    pub definition: Definition,
    pub handlers: BTreeMap<String, Handler>,
}

/// The RPC service (TypeScript: `Service`).
pub struct Service {
    bus: Arc<crate::bus::Bus>,
    /// Domain registrations, last one wins per ID (TypeScript:
    /// `registrations.get(rpcID)?.at(-1)`).
    registrations: Arc<Mutex<Vec<Registration>>>,
    /// Set once the service closes; further calls fail as unavailable
    /// (TypeScript: the `closed` Deferred).
    closed: Mutex<bool>,
}

impl Service {
    pub fn new(bus: Arc<crate::bus::Bus>) -> Service {
        Service {
            bus,
            registrations: Mutex::new(Vec::new()),
            closed: Mutex::new(false),
        }
    }

    /// Registers a domain with its handlers (TypeScript: `register`).
    /// Returns a dispose that removes this registration.
    pub fn register(&self, definition: Definition, handlers: BTreeMap<String, Handler>) -> Arc<dyn Fn() + Send + Sync> {
        let marker = Arc::new(());
        self.registrations.lock().unwrap().push(Registration {
            marker: Arc::clone(&marker),
            definition,
            handlers,
        });
        let registrations = std::sync::Arc::clone(&self.registrations);
        Arc::new(move || {
            let mut list = registrations.lock().unwrap();
            if let Some(position) = list
                .iter()
                .position(|entry| Arc::ptr_eq(&entry.marker, &marker))
            {
                list.remove(position);
            }
        })
    }

    /// Calls a method on a registered domain (TypeScript: `call`).
    pub fn call(&self, rpc_id: &str, method: &str, input: &str) -> Result<String, Failure> {
        if *self.closed.lock().unwrap() {
            return Err(Failure::new(
                FAILURE_UNAVAILABLE,
                format!("RPC is unavailable: {rpc_id}"),
            ));
        }
        let entry = {
            let registrations = self.registrations.lock().unwrap();
            registrations
                .iter()
                .filter(|entry| entry.definition.id == rpc_id)
                .last()
                .cloned()
        };
        let Some(entry) = entry else {
            return Err(Failure::new(
                FAILURE_UNAVAILABLE,
                format!("RPC is unavailable: {rpc_id}"),
            ));
        };
        let Some(definition) = entry.definition.methods.get(method) else {
            return Err(Failure::new(
                FAILURE_METHOD_NOT_FOUND,
                format!("Unknown RPC method: {rpc_id}.{method}"),
            ));
        };
        let Some(handler) = entry.handlers.get(method) else {
            return Err(Failure::new(
                FAILURE_METHOD_NOT_FOUND,
                format!("Unknown RPC method: {rpc_id}.{method}"),
            ));
        };
        let parsed = validate(&definition.input, input)
            .map_err(|error| Failure::new(FAILURE_INVALID_INPUT, error))?;
        match handler(&parsed) {
            Ok(result) => validate(&definition.output, &result)
                .map_err(|error| Failure::new(FAILURE_INVALID_OUTPUT, error)),
            Err(error) => {
                if !definition.errors.contains_key(&error.kind) {
                    return Err(Failure::new(
                        FAILURE_INTERNAL,
                        format!("Undeclared RPC error: {}", error.kind),
                    ));
                }
                Err(match error.data {
                    Some(data) => Failure::with_data(&error.kind, error.message.clone(), data),
                    None => Failure::new(&error.kind, error.message.clone()),
                })
            }
        }
    }

    /// Publishes a domain event on the bus (TypeScript: the returned
    /// `events.emit`).
    pub fn emit(&self, definition: &Definition, event: &str, data: &str) -> Result<(), Failure> {
        let Some(registered) = definition.events.get(event) else {
            return Err(Failure::new(
                FAILURE_METHOD_NOT_FOUND,
                format!("Unknown RPC event: {}.{}", definition.id, event),
            ));
        };
        let validated =
            validate(&registered.schema, data).map_err(|error| Failure::new(FAILURE_INVALID_INPUT, error))?;
        let kind = eventType(definition, event);
        let mut payload = std::collections::HashMap::new();
        payload.insert("data".to_string(), validated);
        self.bus
            .publish(
                &crate::bus::DurableDefinition {
                    kind,
                    version: 0,
                    aggregate_field: "sessionID".to_string(),
                },
                payload,
                crate::bus::PublishOptions {
                    global: false,
                    ..crate::bus::PublishOptions::default()
                },
                None,
            )
            .map_err(|error| Failure::new(FAILURE_INTERNAL, error.message))?;
        Ok(())
    }

    /// A client bound to one definition (TypeScript: `client`). Each method
    /// delegates through `call`.
    pub fn client(&self, definition: &Definition) -> Client<'_> {
        Client {
            service: self,
            definition: definition.clone(),
        }
    }

    /// Closes the service; later calls answer `rpc.unavailable`
    /// (TypeScript: `close`).
    pub fn close(&self) {
        *self.closed.lock().unwrap() = true;
    }
}

/// A typed client over one definition (TypeScript: `RpcClient`).
pub struct Client<'a> {
    service: &'a Service,
    definition: Definition,
}

impl<'a> Client<'a> {
    /// Invokes one method by name (TypeScript: the generated method fns).
    pub fn call(&self, method: &str, input: &str) -> Result<String, Failure> {
        self.service.call(&self.definition.id, method, input)
    }

    /// Subscribes to one of the domain's events
    /// (TypeScript: `events.subscribe`).
    pub fn subscribe(&self, event: &str) -> Result<crate::bus::Subscription, Failure> {
        let Some(registered) = self.definition.events.get(event) else {
            return Err(Failure::new(
                FAILURE_METHOD_NOT_FOUND,
                format!("Unknown RPC event: {}.{}", self.definition.id, event),
            ));
        };
        let kind = eventType(&self.definition, event);
        Ok(self.service.bus.subscribeTypes(&[&kind]))
    }
}
