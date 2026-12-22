//! Non-unix file-tool helpers (Roma: agent/filetools_other.go): no special
//! file detection on platforms std does not expose it for.

use std::path::Path;

pub fn is_special(_path: &Path) -> bool {
    false
}
