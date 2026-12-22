//! Connection, runtime and sorting helpers for server commands.

use std::future::Future;
use std::sync::Arc;

use romacode_api::client::Client;
use romacode_api::generated::types::LocationQueryInput;
use romacode_api::transport::{Reqwest, Transport};
use romacode_local::paths::Paths;
use romacode_service::connect::{self, Connection, Env, Options};
use romacode_service::probe::Endpoint;
use romacode_util::error;
use serde_json::Value;

use super::Context;

pub use romacode_api::js::locale_compare;

/// Runs `future` to completion on a runtime of its own; handlers are synchronous.
pub fn block_on<F: Future>(future: F) -> error::Result<F::Output> {
    Ok(tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(future))
}

/// A client and the connection it uses. The connection is private so that a caller cannot drop
/// it apart from the client: dropping a standalone connection stops its server.
pub struct Connected {
    pub client: Client,
    _connection: Connection,
}

impl Connected {
    /// The server's URL and credentials, for requests outside the generated client.
    pub fn endpoint(&self) -> &Endpoint {
        &self._connection.endpoint
    }
}

/// `ServerConnection.resolve()` with the command's `--server` and `--standalone`, and a client for it.
/// Keep the result for as long as the command talks to the server.
pub async fn connect(context: &Context) -> error::Result<Connected> {
    connect_in(context, &Paths::from_env()?, &Env::from_env(), false, false, Arc::new(Reqwest::default())).await
}

/// Follows a managed service across port and password changes. Mini also requests replacement of a mismatched
/// service.
pub async fn connect_following(context: &Context) -> error::Result<Connected> {
    connect_in(context, &Paths::from_env()?, &Env::from_env(), false, true, Arc::new(Reqwest::default())).await
}

/// `ServerConnection.resolve({ autostart: false })` (`run`): a running service, else a standalone server, so a
/// one-off command never leaves a new service running.
pub async fn connect_without_autostart(context: &Context) -> error::Result<Connected> {
    connect_in(context, &Paths::from_env()?, &Env::from_env(), true, false, Arc::new(Reqwest::default())).await
}

impl Connected {
    /// True for a registered background service (`Resolved.service` in TS).
    pub fn is_service(&self) -> bool {
        matches!(self._connection.source, connect::Source::Service { .. })
    }

    /// True for a private server started for this command alone (`Resolved.standalone` in TS).
    pub fn is_standalone(&self) -> bool {
        matches!(self._connection.source, connect::Source::Standalone(_))
    }
}

async fn connect_in(
    context: &Context,
    paths: &Paths,
    env: &Env,
    standalone_fallback: bool,
    follow: bool,
    transport: Arc<dyn Transport>,
) -> error::Result<Connected> {
    let connection = connect::resolve(
        transport.clone(),
        paths,
        env,
        &Options {
            server: context.server.server.clone(),
            standalone: context.server.standalone,
            client_version: crate::help::VERSION.to_owned(),
            // Without it, `ServerConnection.resolve()` with no arguments: start the service quietly when none runs.
            standalone_fallback,
            replace: follow,
            on_start: None,
        },
    )
    .await?;
    let client = if follow {
        romacode_service::follow::client(transport, &connection, paths, env)?
    } else {
        connection.endpoint.client(transport)?
    };
    Ok(Connected { client, _connection: connection })
}

/// `{ location: { directory: process.cwd() } }`, the location every read command sends.
pub fn here() -> error::Result<LocationQueryInput> {
    Ok(LocationQueryInput { directory: Some(std::env::current_dir()?.to_string_lossy().into_owned()) })
}

/// `waitForPlugins`: catalog reads return whatever is loaded, and a cold location lists no plugins until its first
/// activation, so one-shot commands poll the plugin list every 25 ms, for up to 5 s, until it has one. A failed
/// read stops the wait.
pub async fn wait_for_plugins(client: &Client, location: Option<LocationQueryInput>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let input = romacode_api::generated::types::PluginListInput { location };
    while let Ok(plugins) = client.plugin_list(&input).await {
        if !plugins.data.is_empty() || std::time::Instant::now() >= deadline {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
}

/// `JSON.stringify(value, null, 2)` plus a newline.
pub fn pretty(value: &Value) -> error::Result<String> {
    Ok(serde_json::to_string_pretty(value)? + "\n")
}

