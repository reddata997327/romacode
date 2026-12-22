//! Missing executable helper (Roma: server/missing_executable.rs): the
//! message a bounded run gets when a command binary is absent.

pub fn message(bin: &str) -> String {
    format!("`{bin}` is not on the PATH of this run; install it or adjust the command")
}

pub fn is_missing(bin: &str) -> bool {
    let Ok(path_var) = std::env::var("PATH") else { return false };
    !path_var
        .split(':')
        .any(|dir| {
            let p = std::path::Path::new(dir).join(bin);
            p.is_file()
        })
}
