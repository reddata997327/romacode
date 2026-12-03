//! Rust counterpart of the TypeScript module `romacode/packages/util/src/duration.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Compact elapsed time, e.g. `850ms`, `12.4s`, `3m 5s`, `2h 10m` or `1d 4h`.
/// Input is milliseconds.
pub fn duration(input: f64) -> String {
    if input < 1000.0 {
        return format!("{}ms", format_number(input));
    }
    if input < 60_000.0 {
        return format!("{:.1}s", input / 1000.0);
    }
    if input < 3_600_000.0 {
        let minutes = (input / 60_000.0).floor() as i64;
        let seconds = ((input % 60_000.0) / 1000.0).floor() as i64;
        return format!("{}m {}s", minutes, seconds);
    }
    if input < 86_400_000.0 {
        let hours = (input / 3_600_000.0).floor() as i64;
        let minutes = ((input % 3_600_000.0) / 60_000.0).floor() as i64;
        return format!("{}h {}m", hours, minutes);
    }
    let days = (input / 86_400_000.0).floor() as i64;
    let hours = ((input % 86_400_000.0) / 3_600_000.0).floor() as i64;
    format!("{}d {}h", days, hours)
}

/// `String(input)` for integral floats prints without a decimal point,
/// matching the JavaScript template literal behavior.
fn format_number(input: f64) -> String {
    if input.fract() == 0.0 && input.abs() < 1e15 {
        format!("{}", input as i64)
    } else {
        format!("{}", input)
    }
}
