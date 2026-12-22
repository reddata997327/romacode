// Ported from `sandbox/types.go` (154 Go LOC).
// Std/external deps: errors, fmt, os, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct ExecRequest {
    pub Argv: Vec<String>,
    pub Workdir: String,
    pub TimeoutMS: i64,
    pub Env: serde_json::Value,
    pub ScopeDomains: Vec<String>,
    pub ScopeCIDRs: Vec<String>,
    pub droppedScope: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ExecResponse {
    pub ExitCode: i64,
    pub Stdout: String,
    pub Stderr: String,
    pub Truncated: bool,
    pub TimedOut: bool,
    pub DurationMS: i64,
}

#[derive(Debug, Clone, Default)]
pub struct KillResponse {
    pub Killed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DeleteResponse {
    pub Deleted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HealthResponse {
    pub OK: bool,
    pub Docker: bool,
    pub Workers: i64,
    pub Version: String,
}

#[derive(Debug, Clone, Default)]
pub struct PanelConfig {
    pub Mode: String,
    pub RunnerURL: String,
    pub RunnerToken: String,
}

    pub fn ModeFromEnv(_err: serde_json::Value) -> serde_json::Value {
        let m = std::env::var("ROMA_SANDBOX_MODE").unwrap_or_default().to_lowercase();
        serde_json::json!(match m.as_str() { "docker" => "docker", "kubernetes" | "kube" => "kubernetes", _ => "none" })
    }

    pub fn PanelConfigFromEnv(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "mode": ModeFromEnv(serde_json::Value::Null),
            "image": std::env::var("ROMA_SANDBOX_IMAGE").unwrap_or_default(),
            "namespace": std::env::var("ROMA_KUBE_NAMESPACE").unwrap_or_default(),
        })
    }

    pub fn IsUnavailable(_err: crate::RomaError) -> serde_json::Value {
        let e = _err.to_string().to_lowercase();
        serde_json::json!(e.contains("unavailable") || e.contains("not found") || e.contains("connection refused"))
    }

pub const ModeRequired: &str = "required";
pub const ModeOff: &str = "off";
pub const EnvSandboxMode: &str = "Roma_SANDBOX";
pub const EnvRunnerURL: &str = "Roma_RUNNER_URL";
pub const EnvRunnerToken: &str = "Roma_RUNNER_TOKEN";
pub const EnvWorkerImage: &str = "Roma_WORKER_IMAGE";
pub const EnvProxyImage: &str = "Roma_EGRESS_PROXY_IMAGE";
pub const EnvWorkspaceRoot: &str = "Roma_WORKSPACE_ROOT";
pub const EnvAuditRoot: &str = "Roma_AUDIT_ROOT";
pub const EnvTaskNetPrefix: &str = "Roma_TASK_NET_PREFIX";
pub const EnvEgressNet: &str = "Roma_EGRESS_NET";
pub const EnvRunnerBackend: &str = "Roma_RUNNER_BACKEND";
pub const BackendDocker: &str = "docker";
pub const BackendKubernetes: &str = "kubernetes";
// const DefaultRunnerURL = "http: // non-literal, see Go source
pub const DefaultRunnerAddr: &str = ":8789";
pub const DefaultWorkerImage: &str = "roma-worker:local";
pub const DefaultProxyImage: &str = "roma-egress-proxy:local";
pub const DefaultWorkspaceRoot: &str = "/app/data/tasks";
pub const DefaultAuditRoot: &str = "/app/data/egress-audit";
pub const DefaultTaskNetPrefix: &str = "roma-task-";
pub const DefaultEgressNet: &str = "egress-net";
pub const DefaultProxyPort: i64 = 3128;
pub const DefaultSocksPort: i64 = 1080;
pub const DefaultTimeoutMS: i64 = 600000;
pub const MaxTimeoutMS: i64 = 3600000;
// const MaxOutputBytes = 1 << 20 // non-literal, see Go source
pub const MaxEnvValueBytes: i64 = 8192;
pub const LabelTask: &str = "roma.task";
pub const LabelComponent: &str = "roma.component";
pub const LabelManagedBy: &str = "roma.managed_by";
pub const ComponentWorker: &str = "worker";
pub const ComponentProxy: &str = "egress-proxy";
pub const ManagedByRunner: &str = "roma-runner";
pub const WorkerUID: i64 = 10001;
pub const WorkerGID: i64 = 10001;
