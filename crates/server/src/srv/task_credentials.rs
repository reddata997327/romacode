//! Task credentials (Roma: server/task_credentials.rs): per-task credential
//! references, stored masked through the agent creds registry.

pub fn store(session: &str, name: &str, secret: &str) -> Result<String, String> {
    romacode_server::agent::tools_creds::store(&format!("{session}::task_creds"), name, secret)
}

pub fn lookup(session: &str, name: &str) -> Result<String, String> {
    romacode_server::agent::tools_creds::lookup(&format!("{session}::task_creds"), name)
}
