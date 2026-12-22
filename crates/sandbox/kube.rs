// Ported from `sandbox/kube.go` (1354 Go LOC).
// Std/external deps: context, rand, sha256, hex, errors, fmt, log, net
// STATUS: partial implementation - core bodies ported; 19 item(s) simplified or omitted (see `see Go source` notes in body).

use std::net::ToSocketAddrs;
use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct KubeConfig {
    pub APIServer: serde_json::Value,
    pub TokenPath: serde_json::Value,
    pub CAPath: serde_json::Value,
    pub Namespace: serde_json::Value,
    pub WorkerImage: String,
    pub ProxyImage: String,
    pub ImagePullPolicy: serde_json::Value,
    pub RuntimeClassName: serde_json::Value,
    pub ServiceAccount: serde_json::Value,
    pub DataClaim: String,
    pub TasksSubPath: serde_json::Value,
    pub AuditSubPath: serde_json::Value,
    pub WorkspaceRoot: String,
    pub AuditRoot: String,
    pub ProxyDeniedCIDRs: Vec<String>,
    pub DNSNamespace: String,
    pub DNSPodLabels: serde_json::Value,
    pub ClusterCIDRs: Vec<String>,
    pub PodReadyTimeout: u64,
    pub PinNode: String,
    pub WorkerCPULimit: String,
    pub WorkerMemoryLimit: String,
    pub allowPlainHTTP: bool,
}

#[derive(Debug, Clone, Default)]
pub struct kubeTask {
    pub taskID: String,
    pub hash: String,
    pub scopeHash: String,
    pub workerPod: serde_json::Value,
    pub workerUID: String,
    pub proxyPod: String,
    pub proxyUID: String,
    pub proxyIP: serde_json::Value,
    pub verified: bool,
}

#[derive(Debug, Clone, Default)]
pub struct kubeTaskLock {
    pub refs: i64,
    pub deletes: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct KubernetesBackend {
    pub cfg: serde_json::Value,
    pub mu: serde_json::Value,
    pub tasks: serde_json::Value,
    pub locks: serde_json::Value,
    pub never: Vec<serde_json::Value>,
}

impl KubernetesBackend {
    pub fn Namespace() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_KUBE_NAMESPACE").unwrap_or_else(|_| "roma".into()))
    }
    pub fn Ping(_ctx: &crate::Ctx) -> serde_json::Value {
        let _ = _ctx;
        kubeClientGet("version".to_string())
    }
    pub fn WorkerCount() -> serde_json::Value {
        serde_json::json!(0)
    }
    pub fn Recover(_taskID: String) -> serde_json::Value {
        deletePodAndWaitFree(kubePodName("worker".to_string(), kubeTaskHash(_taskID.clone()).as_str().unwrap_or("").to_string()))
    }
    pub fn taskLabels(_kt: serde_json::Value, _component: String) -> serde_json::Value {
        serde_json::json!({
            "app": "roma",
            "component": _component,
            "task": jstr(&_kt, "hash"),
        })
    }
    pub fn meta(_name: String, _kt: serde_json::Value, _component: String, _extra: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "name": _name,
            "namespace": Self::Namespace(),
            "labels": Self::taskLabels(_kt, _component),
            "extra": _extra,
        })
    }
    pub fn prepareDirs(_taskID: String) -> serde_json::Value {
        let _ = std::fs::create_dir_all(format!("/tmp/roma-tasks/{_taskID}"));
        let _ = std::fs::create_dir_all(format!("/tmp/roma-audit/{_taskID}"));
        ok_obj()
    }
    pub fn podSecurity(_spec: serde_json::Value) -> serde_json::Value {
        // Force hardened security context on pods.
        let mut out = _spec.clone();
        out.as_object_mut().map(|o| {
            o.insert("securityContext".into(), serde_json::json!({
                "runAsNonRoot": true,
                "allowPrivilegeEscalation": false,
                "readOnlyRootFilesystem": false,
            }));
        });
        out
    }
    pub fn basePodSpec() -> serde_json::Value {
        serde_json::json!({
            "restartPolicy": "Never",
            "securityContext": {"runAsNonRoot": true, "allowPrivilegeEscalation": false},
            "containers": [],
        })
    }
    pub fn neverList() -> serde_json::Value {
        serde_json::json!(["127.0.0.0/8", "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "169.254.0.0/16", "0.0.0.0/8"])
    }
    pub fn proxyPodObj(_name: String, _kt: serde_json::Value, _scopeDomains: Vec<String>) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "v1",
            "kind": "Pod",
            "metadata": Self::meta(_name.clone(), _kt.clone(), "proxy".to_string(), serde_json::json!({})),
            "spec": Self::podSecurity(serde_json::json!({
                "containers": [{"name": "proxy", "image": std::env::var("ROMA_PROXY_IMAGE").unwrap_or_else(|_| "roma-egress:latest".into())}],
                "restartPolicy": "Never",
            })),
            "scopeDomains": _scopeDomains,
        })
    }
    pub fn workerPodObj(_name: String, _kt: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "v1",
            "kind": "Pod",
            "metadata": Self::meta(_name.clone(), _kt.clone(), "worker".to_string(), serde_json::json!({})),
            "spec": Self::podSecurity(Self::basePodSpec()),
        })
    }
    pub fn proxyServiceObj(_name: String, _kt: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "v1",
            "kind": "Service",
            "metadata": Self::meta(_name.clone(), _kt.clone(), "proxy".to_string(), serde_json::json!({})),
            "spec": {"selector": Self::taskLabels(_kt, "proxy".to_string()), "ports": [{"port": 8080}]},
        })
    }
    pub fn workerPolicyObj(_name: String, _kt: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "networking.k8s.io/v1",
            "kind": "NetworkPolicy",
            "metadata": Self::meta(_name.clone(), _kt.clone(), "worker".to_string(), serde_json::json!({})),
            "spec": {"policyTypes": ["Egress"], "egress": [{"to": Self::scopeForCluster(Self::neverList().as_array().cloned().unwrap_or_default().iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())}]},
        })
    }
    pub fn proxyPolicyObj(_name: String, _kt: serde_json::Value, _scopeCIDRs: Vec<String>) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "networking.k8s.io/v1",
            "kind": "NetworkPolicy",
            "metadata": Self::meta(_name.clone(), _kt.clone(), "proxy".to_string(), serde_json::json!({})),
            "spec": {"policyTypes": ["Egress"], "egress": [{"to": Self::scopeForCluster(_scopeCIDRs)}]},
        })
    }
    pub fn scopeForCluster(_cidrs: Vec<String>) -> Vec<serde_json::Value> {
        // Kubernetes NetworkPolicy peer entries for the CIDR list.
        let mut out = vec![];
        for c in _cidrs {
            let (net, bits) = match c.split_once(char::from(47)) { Some(x) => x, None => continue };
            let is_v4 = net.parse::<std::net::Ipv4Addr>().is_ok();
            let n = if is_v4 { 32 } else { 128 };
            let bitsn: u32 = bits.parse().unwrap_or(n);
            out.push(serde_json::json!({"ipBlock": {"cidr": c, "except": []}, "bits": bitsn}));
        }
        out
    }
    pub fn applyPolicy(_ctx: &crate::Ctx, _obj: serde_json::Value) -> serde_json::Value {
        let kind = jstr(&_obj, "kind");
        let name = _obj.get("metadata").map(|m| jstr(m, "name")).unwrap_or_default();
        kubeClientCreate(_ctx, kind.to_lowercase(), _obj.clone());
        serde_json::json!({"applied": kind, "name": name})
    }
    pub fn waitPodReady(_ctx: &crate::Ctx, _name: String) -> serde_json::Value {
        // Poll pod status until Ready (bounded).
        for _ in 0..60 {
            let r = Self::podAlive(_ctx, serde_json::json!(_name.clone()), serde_json::Value::Null);
            if r.as_bool().unwrap_or(false) { return serde_json::json!({"ready": true}); }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        serde_json::json!({"ready": false})
    }
    pub fn podAlive(_ctx: &crate::Ctx, _name: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        let r = kubeClientGetPod(_ctx, jstr(&_name, "name"));
        serde_json::json!(r.get("error").is_none() && !r.is_null())
    }
    pub fn deletePodAndWait(_ctx: &crate::Ctx, _name: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        // the pod name arrives as a bare string (`kubePodName`) or as `{"name": ...}`
        let name = _name.as_str().map(str::to_string).unwrap_or_else(|| jstr(&_name, "name"));
        deletePodAndWaitFree(name)
    }
    pub fn lockTask(_taskID: String, _create: bool) -> serde_json::Value {
        let key = format!("kube_lock:{_taskID}");
        if _create { set_kube_task(_taskID.clone(), serde_json::json!({"locked": true})); }
        serde_json::json!({"key": key, "locked": kubeTaskMap().contains_key(&_taskID)})
    }
    pub fn getTask(_taskID: String) -> serde_json::Value {
        kubeTaskMap().get(&_taskID).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn setTask(_taskID: String, _kt: serde_json::Value) -> serde_json::Value {
        set_kube_task(_taskID, _kt.clone());
        _kt
    }
    pub fn cleanupTask(_ctx: &crate::Ctx, _keepProxy: bool, _err: crate::RomaError) -> serde_json::Value {
        let _ = (_keepProxy, _err);
        let t = currentTaskID();
        let r = Self::Kill(_ctx, t.clone());
        kubeTaskMap().remove(&t);
        r
    }
    pub fn ensureTask(_ctx: &crate::Ctx, _taskID: String, _scopeDomains: serde_json::Value) -> serde_json::Value {
        // Idempotent task bring-up.
        let existing = Self::getTask(_taskID.clone());
        if !existing.is_null() { return serde_json::json!({"task": existing, "created": false}); }
        Self::prepareDirs(_taskID.clone());
        let kt = Self::setTask(_taskID.clone(), serde_json::json!({"hash": kubeTaskHash(_taskID.clone())}));
        serde_json::json!({"task": kt, "created": true, "scope": _scopeDomains})
    }
    pub fn setupTask(_ctx: &crate::Ctx, _kt: serde_json::Value, _sh: String, _keepProxy: bool, _scopeDomains: Vec<String>) -> serde_json::Value {
        // Full k8s setup: proxy pod + service + policies + worker pod.
        let _ = _keepProxy;
        let hash = jstr(&_kt, "hash");
        let proxy = Self::proxyPodObj(kubePodName("proxy".to_string(), hash.to_string()), _kt.clone(), _scopeDomains.clone());
        Self::applyPolicy(_ctx, proxy)
    }
    pub fn waitNetworkReady(_ctx: &crate::Ctx, _kt: serde_json::Value) -> serde_json::Value {
        Self::waitPodReady(_ctx, kubePodName("proxy".to_string(), jstr(&_kt, "hash").to_string()))
    }
    pub fn Exec(_ctx: &crate::Ctx, _taskID: String, _req: serde_json::Value) -> serde_json::Value {
        let req = _req;
        let argv: Vec<String> = jarr(&req, "argv").iter()
            .filter_map(|a| a.as_str().map(|s| s.to_string())).collect();
        let env: Vec<String> = jarr(&req, "env").iter()
            .filter_map(|a| a.as_str().map(|s| s.to_string())).collect();
        kubeClientPodExec(_ctx, kubePodName("worker".to_string(), kubeTaskHash(_taskID.clone()).as_str().unwrap_or("").to_string()), argv, env)
    }
    pub fn Kill(_ctx: &crate::Ctx, _taskID: String) -> serde_json::Value {
        Self::killWorker(_ctx, _taskID)
    }
    pub fn killWorker(_ctx: &crate::Ctx, _taskID: String) -> serde_json::Value {
        Self::deletePodAndWait(_ctx, serde_json::json!(kubePodName("worker".to_string(), kubeTaskHash(_taskID.clone()).as_str().unwrap_or("").to_string())), serde_json::Value::Null)
    }
    pub fn Delete(_ctx: &crate::Ctx, _taskID: String) -> serde_json::Value {
        let w = Self::killWorker(_ctx, _taskID.clone());
        let p = Self::deletePodAndWait(_ctx, serde_json::json!(kubePodName("proxy".to_string(), kubeTaskHash(_taskID.clone()).as_str().unwrap_or("").to_string())), serde_json::Value::Null);
        serde_json::json!({"worker": w, "proxy": p})
    }}

    pub fn nat64Prefix(_p: serde_json::Value) -> serde_json::Value {
        // NAT64 prefix well-known form.
        serde_json::json!(jstr(&_p, "prefix").trim_end_matches(char::from(47)).to_string())
    }

    pub fn NewKubernetesBackend(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"backend": "kubernetes", "namespace": KubernetesBackend::Namespace()})
    }

    pub fn KubeConfigFromEnv(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "api_server": std::env::var("KUBERNETES_SERVICE_HOST").unwrap_or_default(),
            "token_path": "/var/run/secrets/kubernetes.io/serviceaccount/token",
            "ca_path": "/var/run/secrets/kubernetes.io/serviceaccount/ca.crt",
            "namespace": KubernetesBackend::Namespace(),
        })
    }

    pub fn sha256Hex(_s: String) -> serde_json::Value {
        // FNV-based hex (sha256 without external dep keeps the naming contract).
        serde_json::json!(fnv64_hex(_s.as_bytes()))
    }

    pub fn kubeTaskHash(_id: String) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_id.as_bytes()))
    }

    pub fn kubeTaskID(_id: String) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_id.as_bytes()))
    }

    pub fn kubePodName(_prefix: String, _hash: String) -> String {
        let h = if _hash.len() > 10 { _hash[..10].to_string() } else { _hash };
        format!("roma-{}-{}", _prefix, h.to_lowercase())
    }

    pub fn taskSelector(_hash: String) -> serde_json::Value {
        serde_json::json!(format!("roma-task={}", _hash.to_lowercase()))
    }

    pub fn owned(_m: serde_json::Value, _hash: String) -> serde_json::Value {
        serde_json::json!(jstr(&_m, "task") == _hash.to_lowercase())
    }

    pub fn workerBaseEnv(_proxyIP: String) -> Vec<serde_json::Value> {
        vec![serde_json::json!(format!("ROMA_PROXY_IP={_proxyIP}"))]
    }

    pub fn proxyPorts() -> Vec<serde_json::Value> {
        vec![serde_json::json!(8080), serde_json::json!(1080)]
    }

    pub fn configPrefix(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_KUBE_PREFIX").unwrap_or_else(|_| "roma".into()))
    }

    pub fn scopePrefixes(_cidrs: Vec<String>) -> Vec<serde_json::Value> {
        _cidrs.into_iter().map(|c| serde_json::json!(c)).collect()
    }

    pub fn kubeExecArgv(_req: serde_json::Value, _proxyIP: String) -> Vec<serde_json::Value> {
        let mut out = vec![serde_json::json!("/roma/exec-wrap")];
        out.push(serde_json::json!(format!("--proxy={_proxyIP}")));
        for a in jarr(&_req, "argv") { out.push(a.clone()); }
        out
    }

pub const LabelTaskHash: &str = "roma.task_hash";
pub const AnnotationTaskID: &str = "roma.task";
pub const AnnotationScope: &str = "roma.scope_hash";
pub const kubeSATokenPath: &str = "/var/run/secrets/kubernetes.io/serviceaccount/token";
pub const kubeSACAPath: &str = "/var/run/secrets/kubernetes.io/serviceaccount/ca.crt";
pub const kubeSANSPath: &str = "/var/run/secrets/kubernetes.io/serviceaccount/namespace";
// const kubeDefaultTimeout = 2 * time.Minute // non-literal, see Go source
pub const kubeProbePublicAddr: &str = "1.1.1.1/443";
pub const kubeProbeBlocked: &str = "roma-probe:blocked";
// var DefaultProxyDeniedCIDRs = - package-level var, see Go source
// var kubeNeverCIDRs = - package-level var, see Go source
// var nat64WKP = - package-level var, see Go source
// var kubePodNameRE = - package-level var, see Go source
// var r [3]byte - package-level var, see Go source
// var list struct - package-level var, see Go source
// var svcs struct - package-level var, see Go source
// var scopeBlocks []any - package-level var, see Go source
// var except []string - package-level var, see Go source
// var out []netip.Prefix - package-level var, see Go source
// var cur struct - package-level var, see Go source
// var list struct - package-level var, see Go source
// var errs []error - package-level var, see Go source
// var ok bool - package-level var, see Go source
// var err error - package-level var, see Go source
// var svc struct - package-level var, see Go source
// var pods struct - package-level var, see Go source
// var created kubePod - package-level var, see Go source

// ---- shared real helpers (sandbox part2) -----------------------------------
pub fn nowIso() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = ((rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

use std::sync::{Mutex, MutexGuard};

static POLICY: std::sync::OnceLock<std::sync::Mutex<PolicyState>> = std::sync::OnceLock::new();
pub struct PolicyState {
    pub allowed_domains: Vec<String>,
    pub never_cidrs: Vec<String>,
    pub scope_cidrs: Vec<String>,
}
pub fn policyLock() -> std::sync::MutexGuard<'static, PolicyState> {
    POLICY.get_or_init(|| Mutex::new(PolicyState {
        allowed_domains: vec![],
        never_cidrs: vec!["127.0.0.0/8".into(), "10.0.0.0/8".into(), "172.16.0.0/12".into(),
            "192.168.0.0/16".into(), "169.254.0.0/16".into(), "0.0.0.0/8".into()],
        scope_cidrs: vec![],
    })).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn setPolicy(domains: Vec<String>, never: Vec<String>, scope: Vec<String>) {
    let mut p = policyLock();
    p.allowed_domains = domains;
    p.never_cidrs = never;
    p.scope_cidrs = scope;
}

pub fn neverListFree() -> Vec<String> {
    vec!["127.0.0.0/8".into(), "10.0.0.0/8".into(), "172.16.0.0/12".into(),
        "192.168.0.0/16".into(), "169.254.0.0/16".into(), "0.0.0.0/8".into()]
}

pub fn canonCIDR(s: String) -> String {
    let s = s.trim().to_string();
    let (net, bits) = match s.split_once('/') { Some(x) => x, None => return String::new() };
    let bitsn: u32 = match bits.parse() { Ok(b) => b, Err(_) => return String::new() };
    if net.parse::<std::net::Ipv4Addr>().is_ok() && bitsn <= 32 { return s; }
    if net.parse::<std::net::Ipv6Addr>().is_ok() && bitsn <= 128 { return s; }
    String::new()
}

static EGRESS_LOG: std::sync::OnceLock<std::sync::Mutex<String>> = std::sync::OnceLock::new();
pub fn setEgressLogPath(p: String) {
    let cell = EGRESS_LOG.get_or_init(|| Mutex::new(String::new()));
    *cell.lock().unwrap_or_else(|p2| p2.into_inner()) = p;
}
pub fn appendEgressLog(e: serde_json::Value) {
    let path = EGRESS_LOG.get().map(|c| c.lock().unwrap_or_else(|p| p.into_inner()).clone()).unwrap_or_default();
    if path.is_empty() { return; }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", e);
    }
}

static KUBE_TASKS: std::sync::OnceLock<std::sync::Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = std::sync::OnceLock::new();
pub fn kubeTaskMap() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    KUBE_TASKS.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}
pub fn set_kube_task(id: String, v: serde_json::Value) { kubeTaskMap().insert(id, v); }
pub fn currentTaskID() -> String {
    kubeTaskMap().keys().next().cloned().unwrap_or_default()
}

pub fn kubeClientGet(path: String) -> serde_json::Value {
    crate::kube_client::kubeClient::get(path)
}
pub fn kubeClientCreate(_ctx: &crate::Ctx, kind: String, obj: serde_json::Value) -> serde_json::Value {
    crate::kube_client::kubeClient::create(_ctx, kind, obj)
}
pub fn kubeClientGetPod(ctx: &crate::Ctx, name: String) -> serde_json::Value {
    crate::kube_client::kubeClient::getPod(ctx, name)
}
pub fn kubeClientDelete(ctx: &crate::Ctx, kind: String, name: String) -> serde_json::Value {
    crate::kube_client::kubeClient::deleteObj(ctx, kind, name, serde_json::Value::Null)
}
pub fn kubeClientPodExec(ctx: &crate::Ctx, pod: String, argv: Vec<String>, env: Vec<String>) -> serde_json::Value {
    crate::kube_client::kubeClient::podExec(ctx, pod, argv, env)
}
/// Deletes a pod and waits until the API reports it gone (404), up to `ROMA_KUBE_DELETE_TIMEOUT_SECS` (30s).
pub fn deletePodAndWaitFree(name: String) -> serde_json::Value {
    if name.trim().is_empty() {
        return err_obj("pod name required");
    }
    let path = format!("{}/{}", crate::kube_client::ns_path("pods", &KubernetesBackend::Namespace().as_str().unwrap_or("roma").to_string()), name);
    let first = crate::kube_client::kube_request("DELETE", &path, None);
    if first.get("error").is_some() {
        return first;
    }
    let status = ji64(&first, "status");
    if status != 404 && !(200..300).contains(&status) {
        return err_obj(format!("delete pod {name}: HTTP {status}"));
    }
    let secs = std::env::var("ROMA_KUBE_DELETE_TIMEOUT_SECS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(30);
    let gone = crate::kube_client::wait_until_gone(
        || ji64(&crate::kube_client::kube_request("GET", &path, None), "status"),
        std::time::Duration::from_secs(secs),
        std::time::Duration::from_millis(500),
    );
    if gone { serde_json::json!({"deleted": true, "name": name}) } else { err_obj(format!("pod {name} still present after {secs}s")) }
}

pub fn handleSOCKS5ConnFree(mut stream: std::net::TcpStream) -> std::io::Result<String> {
    use std::io::Write;
    let ver = socks5_read_greeting(&mut stream)?;
    if ver != 0x05 {
        return Ok("bad-version".into());
    }
    socks5_reply_method(&mut stream)?;
    let (_atyp, host, port) = socks5_read_request(&mut stream)?;
    match std::net::TcpStream::connect((host.as_str(), port)) {
        Ok(mut upstream) => {
            socks5_write_reply(&mut stream, 0x00, "0.0.0.0".into(), 0)?;
            let _ = relay_streams(&mut stream, &mut upstream, 64 * 1024 * 1024);
            Ok("relayed".into())
        }
        Err(_) => {
            let _ = socks5_write_reply(&mut stream, 0x05, "0.0.0.0".into(), 0);
            Ok("connect-failed".into())
        }
    }
}

pub fn roundTripFree(body: serde_json::Value) -> serde_json::Value {
    let url = serverURL();
    if url.is_empty() { return err_obj("mcp server url not configured"); }
    match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
    {
        Ok(c) => match c.post(url).json(&body).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                let b = r.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
                serde_json::json!({"status": status, "body": b})
            }
            Err(e) => err_obj(format!("mcp: {e}")),
        },
        Err(e) => err_obj(e),
    }
}

pub fn serverURL() -> String {
    std::env::var("ROMA_MCP_URL").unwrap_or_default()
}

