//! Generated specx specs for CAT `cl` — one real Spec per tool.
//!
//! Regenerate with `python3 scripts/gen_specs.py`.

use rtools_core::specx::{Check, Parser, Spec};

/// `cl-aws-cost-abuse` — resource-abuse surface: open SES, Lambda-permission abuse for cryptomining (analysis only)
pub static AWS_COST_ABUSE: Spec = Spec {
    tool: "cl-aws-cost-abuse",
    subject: "resource-abuse surface: open SES, Lambda-permission abuse for cryptomining (analysis only)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "over-permission", sev: "medium", title: "excessive permission requested", needles: &["permission.", "read_contacts", "access_fine_location"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "fw-crypto", sev: "medium", title: "firmware crypto material / weak crypto", needles: &["aes", "ecb", "hmac", "hardcoded key"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-aws-enum` — AWS account enumeration: IAM, S3, EC2, Lambda, RDS, metadata across regions
pub static AWS_ENUM: Spec = Spec {
    tool: "cl-aws-enum",
    subject: "AWS account enumeration: IAM, S3, EC2, Lambda, RDS, metadata across regions",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "public-storage", sev: "high", title: "public / anonymous storage access", needles: &["public-read", "allusers", "anonymous", "principal: \"*\""] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-azure-apps` — App Service/Functions audit: deployment creds, env, CORS, auth settings
pub static AZURE_APPS: Spec = Spec {
    tool: "cl-azure-apps",
    subject: "App Service/Functions audit: deployment creds, env, CORS, auth settings",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "payload", sev: "high", title: "payload/loader indicator", needles: &["\\x90\\x90", "shellcode", "meterpreter", "cmd.exe"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-azure-enum` — Azure subscription enumeration: resources, RBAC, storage, VMs
pub static AZURE_ENUM: Spec = Spec {
    tool: "cl-azure-enum",
    subject: "Azure subscription enumeration: resources, RBAC, storage, VMs",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "public-storage", sev: "high", title: "public / anonymous storage access", needles: &["public-read", "allusers", "anonymous", "principal: \"*\""] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "app-secret", sev: "high", title: "application secret/certificate in artifact", needles: &["client_secret", "tenant", "serviceprincipal"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-azure-rbac` — RBAC effective-access solver: who can do what on what
pub static AZURE_RBAC: Spec = Spec {
    tool: "cl-azure-rbac",
    subject: "RBAC effective-access solver: who can do what on what",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-cfn-audit` — CloudFormation/SAM template audit
pub static CFN_AUDIT: Spec = Spec {
    tool: "cl-cfn-audit",
    subject: "CloudFormation/SAM template audit",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "iac-exposure", sev: "high", title: "infrastructure-as-code exposure", needles: &["0.0.0.0/0", "public", "\"\\*\"", "ignore_changes"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-cloudtrail-gap` — logging/monitoring gap analysis: CloudTrail coverage, GuardDuty, Config
pub static CLOUDTRAIL_GAP: Spec = Spec {
    tool: "cl-cloudtrail-gap",
    subject: "logging/monitoring gap analysis: CloudTrail coverage, GuardDuty, Config",
    parser: Parser::Pcap,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "rag-poison", sev: "high", title: "untrusted content entering retrieval context", needles: &["retrieved", "embedding", "chunk", "vector"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "detection-gap", sev: "sigma-gap", title: "no detection rule / coverage marker in artifact", needles: &["detection:", "selection", "title:"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "dotnet-meta", sev: "low", title: ".NET metadata in artifact", needles: &["mscoree", "assembly", "bsjb"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-dep-audit` — dependency audit: vulns, typosquats, abandoned packages
pub static DEP_AUDIT: Spec = Spec {
    tool: "cl-dep-audit",
    subject: "dependency audit: vulns, typosquats, abandoned packages",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "vuln-dependency", sev: "medium", title: "known-vulnerable dependency", needles: &["cve-", "high", "critical"] },
        Check { key: "mitigation", sev: "high", title: "binary mitigation posture", needles: &["aslr", "dep", "cfi", "no pie"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-dockerfile-audit` — Dockerfile/compose audit: root, latest tags, secrets in build
pub static DOCKERFILE_AUDIT: Spec = Spec {
    tool: "cl-dockerfile-audit",
    subject: "Dockerfile/compose audit: root, latest tags, secrets in build",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-ec2-audit` — EC2/EBS/ENI posture: public IPs, SG analysis, IMDSv1, snapshot sharing
pub static EC2_AUDIT: Spec = Spec {
    tool: "cl-ec2-audit",
    subject: "EC2/EBS/ENI posture: public IPs, SG analysis, IMDSv1, snapshot sharing",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "exfil-channel", sev: "high", title: "tunnelling/exfiltration channel in artifact", needles: &["dns", "icmp", "c2", "tunnel", "beacon"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-entra-audit` — Entra ID audit: users, groups, roles, apps, service principals, CA policies
pub static ENTRA_AUDIT: Spec = Spec {
    tool: "cl-entra-audit",
    subject: "Entra ID audit: users, groups, roles, apps, service principals, CA policies",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "app-secret", sev: "high", title: "application secret/certificate in artifact", needles: &["client_secret", "tenant", "serviceprincipal"] },
        Check { key: "macho", sev: "low", title: "Mach-O/iOS binary in artifact", needles: &["mach-o", "cafebabe", "lc_"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-escape-lab` — container-escape technique validation in lab (authorized nodes)
pub static ESCAPE_LAB: Spec = Spec {
    tool: "cl-escape-lab",
    subject: "container-escape technique validation in lab (authorized nodes)",
    parser: Parser::Pcap,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-gce-audit` — GCE posture: external IPs, firewall analysis, os-login, metadata concealment
pub static GCE_AUDIT: Spec = Spec {
    tool: "cl-gce-audit",
    subject: "GCE posture: external IPs, firewall analysis, os-login, metadata concealment",
    parser: Parser::Text,
    artifact_arg: "log",
    hint: "--log <path> | --target <host>",
    checks: &[
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-gcp-enum` — GCP project enumeration: IAM, buckets, GCE, GKE, functions, SQL
pub static GCP_ENUM: Spec = Spec {
    tool: "cl-gcp-enum",
    subject: "GCP project enumeration: IAM, buckets, GCE, GKE, functions, SQL",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "public-storage", sev: "high", title: "public / anonymous storage access", needles: &["public-read", "allusers", "anonymous", "principal: \"*\""] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-gcp-iam` — GCP IAM analyzer: bindings, custom roles, service-account keys
pub static GCP_IAM: Spec = Spec {
    tool: "cl-gcp-iam",
    subject: "GCP IAM analyzer: bindings, custom roles, service-account keys",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privesc-path", sev: "high", title: "local privilege-escalation indicator", needles: &["autopath", "unquoted", "alwaysinstallelevated", "maxsize"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "key-material", sev: "high", title: "wallet or key material in artifact", needles: &["private key", "mnemonic", "xprv", "seed phrase"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-gcp-secrets` — Secret Manager + metadata-in-env review
pub static GCP_SECRETS: Spec = Spec {
    tool: "cl-gcp-secrets",
    subject: "Secret Manager + metadata-in-env review",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-gke-audit` — GKE security: private cluster, node pools, workload identity, network policy
pub static GKE_AUDIT: Spec = Spec {
    tool: "cl-gke-audit",
    subject: "GKE security: private cluster, node pools, workload identity, network policy",
    parser: Parser::Text,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
        Check { key: "jackpot-logic", sev: "high", title: "jackpot/payout logic condition", needles: &["jackpot", "payout", "contribution"] },
        Check { key: "telemetry", sev: "medium", title: "telemetry source addressable by the artifact", needles: &["etw", "syscall", "provider", "monitor"] },
        Check { key: "event-artifact", sev: "low", title: "event log artifact parsed", needles: &["eventid", "event id", "level", "timestamp"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-iam-path` — IAM privilege-escalation path analyzer: policies→actions→resources
pub static IAM_PATH: Spec = Spec {
    tool: "cl-iam-path",
    subject: "IAM privilege-escalation path analyzer: policies→actions→resources",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-image-vuln` — image vulnerability + config scanning (offline DB)
pub static IMAGE_VULN: Spec = Spec {
    tool: "cl-image-vuln",
    subject: "image vulnerability + config scanning (offline DB)",
    parser: Parser::Binary,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
        Check { key: "config-flag", sev: "low", title: "config flag of interest", needles: &["debuggable", "allowbackup", "cleartexttraffic"] },
        Check { key: "auth-surface", sev: "medium", title: "authentication surface probed", needles: &["login", "password", "auth", "401"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-k8s-bench` — CIS benchmark runner: control-plane + node checks
pub static K8S_BENCH: Spec = Spec {
    tool: "cl-k8s-bench",
    subject: "CIS benchmark runner: control-plane + node checks",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "node-privilege", sev: "medium", title: "cluster node privilege surface", needles: &["cluster-admin", "system:node", "kubelet"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-k8s-manifest` — k8s YAML/Helm/Kustomize audit
pub static K8S_MANIFEST: Spec = Spec {
    tool: "cl-k8s-manifest",
    subject: "k8s YAML/Helm/Kustomize audit",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "k8s-privileged", sev: "high", title: "privileged / hostPath pod spec", needles: &["privileged: true", "hostpath", "hostnetwork: true", "hostpid: true"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-lambda-audit` — Lambda/Serverless audit: roles, env vars, layers, triggers
pub static LAMBDA_AUDIT: Spec = Spec {
    tool: "cl-lambda-audit",
    subject: "Lambda/Serverless audit: roles, env vars, layers, triggers",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "audit-gap", sev: "medium", title: "audit/logging trail disabled or incomplete", needles: &["logging: false", "enabled: false", "not configured", "cloudtrail"] },
        Check { key: "function-env", sev: "medium", title: "function environment variables in artifact", needles: &["environment", "aws_lambda", "runtime"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-managed-id` — managed-identity abuse surface: which IDs reach what (analysis)
pub static MANAGED_ID: Spec = Spec {
    tool: "cl-managed-id",
    subject: "managed-identity abuse surface: which IDs reach what (analysis)",
    parser: Parser::Text,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-mfa-report` — MFA/conditional-access gap report: legacy auth, per-user gaps
pub static MFA_REPORT: Spec = Spec {
    tool: "cl-mfa-report",
    subject: "MFA/conditional-access gap report: legacy auth, per-user gaps",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "mfa-gap", sev: "high", title: "MFA not enforced", needles: &["mfa: false", "disabled", "not enforced"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
        Check { key: "fw-inventory", sev: "low", title: "firmware inventory in artifact", needles: &["component", "version", "sbom"] },
        Check { key: "osint-persona", sev: "medium", title: "OSINT persona material in artifact", needles: &["email", "linkedin", "breach", "password"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-pipeline-poison` — pipeline-poisoning surface: PR-triggered jobs with secrets, unpinned actions
pub static PIPELINE_POISON: Spec = Spec {
    tool: "cl-pipeline-poison",
    subject: "pipeline-poisoning surface: PR-triggered jobs with secrets, unpinned actions",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "acl-abuse", sev: "high", title: "abusive ACL/ACE relationships in artifact", needles: &["genericall", "writedacl", "genericwrite", "owns"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "import-table", sev: "medium", title: "suspicious import in artifact", needles: &["loadlibrary", "virtualalloc", "createremotethread", "socket"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-policy-engine` — unified policy-as-code runner over all IaC + live cloud state
pub static POLICY_ENGINE: Spec = Spec {
    tool: "cl-policy-engine",
    subject: "unified policy-as-code runner over all IaC + live cloud state",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-rbac-abuse` — RBAC escalation paths: pods/exec, escalation verbs, token theft paths (analysis)
pub static RBAC_ABUSE: Spec = Spec {
    tool: "cl-rbac-abuse",
    subject: "RBAC escalation paths: pods/exec, escalation verbs, token theft paths (analysis)",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "wildcard-permission", sev: "high", title: "wildcard permission grant", needles: &["\"action\": \"*\"", "notaction", "allows all", "\"\\*\""] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "binary-meta", sev: "low", title: "binary analysis metadata", needles: &["sections", "symbols", "strings"] },
        Check { key: "credential-artifact", sev: "high", title: "credential material present in artifact", needles: &["password", "ntlm", "login data", "id_rsa", "private key"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-runtime-audit` — container runtime posture: privileged pods, hostPath, caps, seccomp
pub static RUNTIME_AUDIT: Spec = Spec {
    tool: "cl-runtime-audit",
    subject: "container runtime posture: privileged pods, hostPath, caps, seccomp",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "privileged-token", sev: "high", title: "privileged token / impersonation handles", needles: &["seimpersonate", "seassignprimarytoken", "debug privilege"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "boundary", sev: "high", title: "isolation boundary condition in artifact", needles: &["privileged", "cap_sys_admin", "host", "0.0.0.0/0"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-secret-scan-ci` — repo+CI secret scanning: history, artifacts, caches
pub static SECRET_SCAN_CI: Spec = Spec {
    tool: "cl-secret-scan-ci",
    subject: "repo+CI secret scanning: history, artifacts, caches",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "pipeline-inject", sev: "high", title: "CI pipeline injection surface", needles: &["pull_request_target", "curl | bash", "secrets.", "${{ github.event"] },
        Check { key: "balance-cache", sev: "high", title: "balance read from cache (stale-state risk)", needles: &["balance", "cache", "ttl", "redis"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-secrets-audit` — Secrets Manager/SSM parameter review: rotation, plaintext-in-env
pub static SECRETS_AUDIT: Spec = Spec {
    tool: "cl-secrets-audit",
    subject: "Secrets Manager/SSM parameter review: rotation, plaintext-in-env",
    parser: Parser::Dir,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "hardcoded-secret", sev: "high", title: "hardcoded credential in the client", needles: &["api_key", "secret", "bearer", "akia"] },
        Check { key: "update-check", sev: "medium", title: "update mechanism in artifact", needles: &["update", "ota", "version"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-supply-sig` — image provenance: signatures (cosign), admission-control enforcement
pub static SUPPLY_SIG: Spec = Spec {
    tool: "cl-supply-sig",
    subject: "image provenance: signatures (cosign), admission-control enforcement",
    parser: Parser::Binary,
    artifact_arg: "file",
    hint: "--file <path> | --target <host>",
    checks: &[
        Check { key: "sig-replay", sev: "high", title: "signature check missing nonce/chain binding", needles: &["ecrecover", "keccak256", "nonce"] },
        Check { key: "container-root", sev: "high", title: "container runs as root / privileged", needles: &["user root", "privileged", "latest", "security_opt"] },
        Check { key: "yara-match", sev: "high", title: "signature match in artifact", needles: &["rule ", "matched", "yara"] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// `cl-tf-audit` — Terraform analysis: misconfigs, drift hints, secret literals
pub static TF_AUDIT: Spec = Spec {
    tool: "cl-tf-audit",
    subject: "Terraform analysis: misconfigs, drift hints, secret literals",
    parser: Parser::Dir,
    artifact_arg: "config",
    hint: "--config <path> | --target <host>",
    checks: &[
        Check { key: "secret-in-context", sev: "high", title: "credential material inside model context", needles: &["sk-", "ghp_", "bearer ", "api_key"] },
        Check { key: "secret-in-artifact", sev: "high", title: "credential material in artifact", needles: &["akia", "aws_secret_access_key", "client_secret", "private_key"] },
        Check { key: "iac-exposure", sev: "high", title: "infrastructure-as-code exposure", needles: &["0.0.0.0/0", "public", "\"\\*\"", "ignore_changes"] },
        Check { key: "config-mismatch", sev: "medium", title: "server/client configuration drift", needles: &["rtp", "max_bet", "denomination", "volatility"] },
        Check { key: "credential-material", sev: "high", title: "credential material recovered from artifact", needles: &["ntlm", "password", "sekrits", "hash"] },
        Check { key: "embedded-config", sev: "medium", title: "embedded configuration in artifact", needles: &["password", "config", "json", "key="] },
    ],
    ports: &[443, 6443, 2375, 10250],
    device: &[],
};

/// All `cl` specs, keyed by tool id at runtime via [`SPECS`].
pub static SPECS: &[(&str, &Spec)] = &[
    ("cl-aws-cost-abuse", &AWS_COST_ABUSE),
    ("cl-aws-enum", &AWS_ENUM),
    ("cl-azure-apps", &AZURE_APPS),
    ("cl-azure-enum", &AZURE_ENUM),
    ("cl-azure-rbac", &AZURE_RBAC),
    ("cl-cfn-audit", &CFN_AUDIT),
    ("cl-cloudtrail-gap", &CLOUDTRAIL_GAP),
    ("cl-dep-audit", &DEP_AUDIT),
    ("cl-dockerfile-audit", &DOCKERFILE_AUDIT),
    ("cl-ec2-audit", &EC2_AUDIT),
    ("cl-entra-audit", &ENTRA_AUDIT),
    ("cl-escape-lab", &ESCAPE_LAB),
    ("cl-gce-audit", &GCE_AUDIT),
    ("cl-gcp-enum", &GCP_ENUM),
    ("cl-gcp-iam", &GCP_IAM),
    ("cl-gcp-secrets", &GCP_SECRETS),
    ("cl-gke-audit", &GKE_AUDIT),
    ("cl-iam-path", &IAM_PATH),
    ("cl-image-vuln", &IMAGE_VULN),
    ("cl-k8s-bench", &K8S_BENCH),
    ("cl-k8s-manifest", &K8S_MANIFEST),
    ("cl-lambda-audit", &LAMBDA_AUDIT),
    ("cl-managed-id", &MANAGED_ID),
    ("cl-mfa-report", &MFA_REPORT),
    ("cl-pipeline-poison", &PIPELINE_POISON),
    ("cl-policy-engine", &POLICY_ENGINE),
    ("cl-rbac-abuse", &RBAC_ABUSE),
    ("cl-runtime-audit", &RUNTIME_AUDIT),
    ("cl-secret-scan-ci", &SECRET_SCAN_CI),
    ("cl-secrets-audit", &SECRETS_AUDIT),
    ("cl-supply-sig", &SUPPLY_SIG),
    ("cl-tf-audit", &TF_AUDIT),
];
