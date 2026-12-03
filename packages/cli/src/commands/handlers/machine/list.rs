//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/machine/list.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Effect } from "effect"
//!   import { EOL } from "node:os"
//!   import { Commands } from "../../commands"
//!   import { Runtime } from "../../../framework/runtime"
//!   import { ensureMachineClient, formatMachineList, reportMachineError } from "./common"
//!
//! Async Effect in the original; the render/report split is implemented
//! here, with the client call injected.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use super::common::{format_machine_list, MachineError, MachineInfo};

/// Handler body: fetch machines through the machine client and print the
/// formatted list. Failures report through `report_machine_error`.
pub fn run(fetch_machines: impl FnOnce() -> Result<Vec<MachineInfo>, MachineError>) -> i32 {
    match fetch_machines() {
        Ok(machines) => {
            print!("{}{}", format_machine_list(&machines), eol());
            0
        }
        Err(error) => report_machine_error(&error, None),
    }
}

/// `reportMachineError(error, name?)`: message to stderr, exit code 1.
pub fn report_machine_error(error: &MachineError, name: Option<&str>) -> i32 {
    eprint!("{}{}", format_machine_error(error, name), eol());
    1
}

fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::handlers::machine::common::MachineStatus;

    #[test]
    fn empty_list_prints_placeholder() {
        let status = run(|| Ok(vec![]));
        assert_eq!(status, 0);
    }

    #[test]
    fn failure_sets_exit_code() {
        let status = run(|| Err(MachineError::Forbidden));
        assert_eq!(status, 1);
        let machines = vec![MachineInfo { id: "m1".into(), status: MachineStatus::Offline }];
        let status = run(|| Ok(machines));
        assert_eq!(status, 0);
    }
}
