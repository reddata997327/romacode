//! `upgrade` prints installation-specific update instructions and exits with status 1.

use std::path::Path;

use romacode_util::error;

use super::Context;
use crate::args::UpgradeArgs;
use crate::help::VERSION;

pub fn run(_context: &Context, _args: &UpgradeArgs) -> error::Result<()> {
    eprint!("{}", message(VERSION, romacode_util::bundle::server().as_deref()));
    Err(crate::output::Exit(1).into())
}

/// What `upgrade` says in a build of `version`, with `bundled` the `romacode` installed beside it.
fn message(version: &str, bundled: Option<&Path>) -> String {
    const SEPARATE: &str = "`romacode upgrade` updates a separate TypeScript install, not this one.\n";
    if version.starts_with("0.0.0-native-") {
        return format!(
            "This is an Romacode native CLI preview build; re-run the install script to update it and its bundled \
             server.\n{SEPARATE}"
        );
    }
    if let Some(bundled) = bundled {
        return format!(
            "This romacode-native is updated with the romacode installed beside it ({}): run `romacode upgrade`.\n",
            bundled.display()
        );
    }
    if version == "local" {
        return format!("This romacode-native is a source build; rebuild it to update it.\n{SEPARATE}");
    }
    format!("This romacode-native has no updater; update it the way you installed it.\n{SEPARATE}")
}

