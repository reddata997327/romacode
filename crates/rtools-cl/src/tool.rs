use crate::roster::TOOLS;
use crate::tools_cl;
use rtools_core::util::{start_tool, usage};

pub fn run(tool: &str, eng: &str, out: &Option<String>, rest: &[String]) -> std::io::Result<()> {
    match tool {
        "cl-artifact-integrity" => tools_cl::artifact_integrity(eng, out, rest),
        "cl-aws-cost-abuse" => tools_cl::aws_cost_abuse(eng, out, rest),
        "cl-aws-enum" => tools_cl::aws_enum(eng, out, rest),
        "cl-aws-exposure" => tools_cl::aws_exposure(eng, out, rest),
        "cl-azure-apps" => tools_cl::azure_apps(eng, out, rest),
        "cl-azure-enum" => tools_cl::azure_enum(eng, out, rest),
        "cl-azure-exposure" => tools_cl::azure_exposure(eng, out, rest),
        "cl-azure-rbac" => tools_cl::azure_rbac(eng, out, rest),
        "cl-cfn-audit" => tools_cl::cfn_audit(eng, out, rest),
        "cl-cicd-enum" => tools_cl::cicd_enum(eng, out, rest),
        "cl-cloudsql-audit" => tools_cl::cloudsql_audit(eng, out, rest),
        "cl-cloudtrail-gap" => tools_cl::cloudtrail_gap(eng, out, rest),
        "cl-dep-audit" => tools_cl::dep_audit(eng, out, rest),
        "cl-dockerfile-audit" => tools_cl::dockerfile_audit(eng, out, rest),
        "cl-ec2-audit" => tools_cl::ec2_audit(eng, out, rest),
        "cl-entra-audit" => tools_cl::entra_audit(eng, out, rest),
        "cl-escape-lab" => tools_cl::escape_lab(eng, out, rest),
        "cl-etcd-check" => tools_cl::etcd_check(eng, out, rest),
        "cl-exposed-api" => tools_cl::exposed_api(eng, out, rest),
        "cl-gce-audit" => tools_cl::gce_audit(eng, out, rest),
        "cl-gcp-enum" => tools_cl::gcp_enum(eng, out, rest),
        "cl-gcp-iam" => tools_cl::gcp_iam(eng, out, rest),
        "cl-gcp-secrets" => tools_cl::gcp_secrets(eng, out, rest),
        "cl-gcs-audit" => tools_cl::gcs_audit(eng, out, rest),
        "cl-gke-audit" => tools_cl::gke_audit(eng, out, rest),
        "cl-iam-path" => tools_cl::iam_path(eng, out, rest),
        "cl-image-vuln" => tools_cl::image_vuln(eng, out, rest),
        "cl-k8s-bench" => tools_cl::k8s_bench(eng, out, rest),
        "cl-k8s-enum" => tools_cl::k8s_enum(eng, out, rest),
        "cl-k8s-manifest" => tools_cl::k8s_manifest(eng, out, rest),
        "cl-lambda-audit" => tools_cl::lambda_audit(eng, out, rest),
        "cl-managed-id" => tools_cl::managed_id(eng, out, rest),
        "cl-metadata-reach" => tools_cl::metadata_reach(eng, out, rest),
        "cl-mfa-report" => tools_cl::mfa_report(eng, out, rest),
        "cl-pipeline-poison" => tools_cl::pipeline_poison(eng, out, rest),
        "cl-policy-engine" => tools_cl::policy_engine(eng, out, rest),
        "cl-rbac-abuse" => tools_cl::rbac_abuse(eng, out, rest),
        "cl-registry-audit" => tools_cl::registry_audit(eng, out, rest),
        "cl-runtime-audit" => tools_cl::runtime_audit(eng, out, rest),
        "cl-s3-audit" => tools_cl::s3_audit(eng, out, rest),
        "cl-secret-scan-ci" => tools_cl::secret_scan_ci(eng, out, rest),
        "cl-secrets-audit" => tools_cl::secrets_audit(eng, out, rest),
        "cl-storage-audit" => tools_cl::storage_audit(eng, out, rest),
        "cl-supply-sig" => tools_cl::supply_sig(eng, out, rest),
        "cl-tf-audit" => tools_cl::tf_audit(eng, out, rest),
        _ => {
            let mut w = start_tool(out, tool, eng)?;
            let entry = TOOLS.iter().find(|(id, _, _)| *id == tool);
            let hint = entry.map(|(_, p, _)| p.to_string()).unwrap_or_else(|| "(unknown id)".into());
            usage(&mut w, tool, &hint)
        }
    }
}
