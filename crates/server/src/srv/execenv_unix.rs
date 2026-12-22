//! Exec environment (Roma: server/execenv_unix.rs): the working environment
//! a bounded command run gets: the session directory, a minimal PATH and the
//! sealed variable set (see `envseal`).

pub fn build(cwd: &std::path::Path) -> Vec<String> {
    let mut env = vec![
        format!("PWD={}", cwd.display()),
        "PATH=/usr/local/bin:/usr/bin:/bin".to_string(),
        "ROMA_ENGINE=1".to_string(),
    ];
    env.extend(super::envseal::seal(std::env::vars().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().iter()));
    env
}
