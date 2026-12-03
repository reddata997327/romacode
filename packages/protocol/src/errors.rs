//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/errors.ts`.
//!
//! Original imports:
//!   import { Schema } from "effect"
//!   import { Skill } from "@romacode/schema/skill"
//!   import { Location } from "@romacode/schema/location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Every protocol error carries the HTTP status its `httpApiStatus`
/// annotation maps to.
pub trait HttpApiStatus {
    fn http_api_status(&self) -> u16;
}

macro_rules! protocol_error {
    ($name:ident, $status:expr, { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Clone, Default, PartialEq)]
        pub struct $name {
            $(pub $field: $ty,)*
        }
        impl $name {
            pub fn new($($field: $ty),*) -> $name {
                $name { $($field,)* }
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.message)
            }
        }
        impl std::error::Error for $name {}
        impl HttpApiStatus for $name {
            fn http_api_status(&self) -> u16 {
                $status
            }
        }
    };
}

protocol_error!(LocationNotFoundError, 404, {
    location: PublicLocationRef,
    message: String,
});

protocol_error!(InvalidRequestError, 400, {
    message: String,
    kind: Option<String>,
    field: Option<String>,
});

protocol_error!(RpcError, 400, {
    r#type: String,
    message: String,
    data: Option<String>,
});

/// `type`: "rpc.internal" | "rpc.invalid_output".
protocol_error!(RpcInternalError, 500, {
    r#type: String,
    message: String,
    data: Option<String>,
});

impl RpcInternalError {
    pub fn validate_type(value: &str) -> Result<(), String> {
        match value {
            "rpc.internal" | "rpc.invalid_output" => Ok(()),
            other => Err(format!("invalid rpc internal error type: {other}")),
        }
    }
}

protocol_error!(ConflictError, 409, {
    message: String,
    resource: Option<String>,
});

protocol_error!(SessionBusyError, 409, {
    sessionID: String,
    message: String,
});

protocol_error!(ServiceUnavailableError, 503, {
    message: String,
    service: Option<String>,
});

protocol_error!(UnknownError, 500, {
    message: String,
    r#ref: Option<String>,
});

protocol_error!(ProviderNotFoundError, 404, {
    providerID: String,
    message: String,
});

protocol_error!(IntegrationNotFoundError, 404, {
    integrationID: String,
    message: String,
});

protocol_error!(IntegrationAttemptNotFoundError, 404, {
    integrationID: String,
    attemptID: String,
    message: String,
});

protocol_error!(IntegrationMethodNotFoundError, 404, {
    integrationID: String,
    methodID: String,
    message: String,
});

protocol_error!(ProjectNotFoundError, 404, {
    projectID: String,
    message: String,
});

protocol_error!(FileNotFoundError, 404, {
    path: String,
    message: String,
});

protocol_error!(PluginNotFoundError, 404, {
    pluginID: String,
    message: String,
});

protocol_error!(AgentNotFoundError, 404, {
    agentID: String,
    message: String,
});

protocol_error!(SessionNotFoundError, 404, {
    sessionID: String,
    message: String,
});

protocol_error!(MessageNotFoundError, 404, {
    sessionID: String,
    messageID: String,
    message: String,
});

protocol_error!(SkillNotFoundError, 404, {
    skill: String,
    message: String,
});

protocol_error!(SkillLoadError, 502, {
    skill: String,
    message: String,
});

protocol_error!(McpServerNotFoundError, 404, {
    server: String,
    message: String,
});

protocol_error!(CommandNotFoundError, 404, {
    command: String,
    message: String,
});

protocol_error!(CommandExecutionError, 500, {
    command: String,
    message: String,
});

protocol_error!(InvalidCursorError, 400, {
    message: String,
});

protocol_error!(FormNotFoundError, 404, {
    id: String,
    message: String,
});

protocol_error!(FormAlreadySettledError, 409, {
    id: String,
    message: String,
});

protocol_error!(FormInvalidAnswerError, 400, {
    id: String,
    message: String,
});

protocol_error!(PtyNotFoundError, 404, {
    ptyID: String,
    message: String,
});

protocol_error!(PtyFeatureUnsupportedError, 501, {
    feature: String,
    message: String,
});

protocol_error!(ShellNotFoundError, 404, {
    id: String,
    message: String,
});

protocol_error!(ModelNotFoundError, 404, {
    providerID: String,
    modelID: String,
    message: String,
});

/// The model exists but cannot serve this request, such as a chat model asked for images.
protocol_error!(UnsupportedModelError, 422, {
    providerID: String,
    modelID: String,
    capability: String,
    message: String,
});

/// The provider rejected or failed the request after the server sent it.
protocol_error!(ProviderRequestError, 502, {
    providerID: String,
    /// "authentication" | "rate_limit" | "content_filter" | "invalid_request" |
    /// "overloaded" | "provider".
    reason: String,
    message: String,
    status: Option<i32>,
    retryAfterMs: Option<i32>,
});

impl ProviderRequestError {
    /// Validation sketch for the reason literal union.
    pub fn validate_reason(value: &str) -> Result<(), String> {
        match value {
            "authentication" | "rate_limit" | "content_filter" | "invalid_request" | "overloaded" | "provider" => Ok(()),
            other => Err(format!("invalid provider failure reason: {other}")),
        }
    }
}

protocol_error!(AutomationNotFoundError, 404, {
    automationID: String,
    message: String,
});

protocol_error!(VideoNotFoundError, 404, {
    videoID: String,
    message: String,
});

protocol_error!(BlobNotFoundError, 404, {
    blobID: String,
    message: String,
});

protocol_error!(ArtifactNotFoundError, 404, {
    artifactID: String,
    message: String,
});

protocol_error!(MachineNotFoundError, 404, {
    machine: String,
    message: String,
});

protocol_error!(PushDeviceNotFoundError, 404, {
    deviceID: String,
    message: String,
});

/// `Location.PublicRef` (from `@romacode/schema/location`), inlined for
/// self-containment.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicLocationRef {
    pub directory: String,
}
