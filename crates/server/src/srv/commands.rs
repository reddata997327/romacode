//! Engine commands (Roma: server/commands.rs): the operator command
//! vocabulary the engine endpoint accepts.

pub const COMMANDS: [&str; 6] = ["run", "pause", "resume", "stop", "report", "archive"];

pub fn parse(text: &str) -> Option<(&'static str, String)> {
    let (cmd, rest) = text.trim().split_once(' ').unwrap_or((text.trim(), ""));
    COMMANDS
        .iter()
        .find(|c| **c == cmd)
        .map(|c| (*c, rest.trim().to_string()))
}
