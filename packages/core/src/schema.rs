//! Rust counterpart of the TypeScript module `romacode/packages/core/src/schema.ts`.
//!
//! Shared schema primitives. In TypeScript this re-exports the base schema
//! builders (`AbsolutePath`, `DateTimeUtcFromMillis`, `NonNegativeInt`,
//! `PositiveInt`, `RelativePath`, `optional`, `statics`) and defines
//! `DeepMutable`. In Rust the branded path/number primitives are type aliases
//! and validation helpers; the `DeepMutable` concern disappears because Rust
//! types are owned/mutable by construction, but the alias is kept so call
//! sites and docs line up with the TypeScript source.
//!
//! Original imports:
//!   import {
//!     AbsolutePath, DateTimeUtcFromMillis, NonNegativeInt, optional,
//!     PositiveInt, RelativePath, statics,
//!   } from "@romacode/schema/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Branded absolute filesystem path (TypeScript: `AbsolutePath`).
///
/// Accepts both Unix and Windows absolute forms; `validate` mirrors the
/// schema's runtime check.
pub type AbsolutePath = String;

/// Validates an absolute path (TypeScript: `AbsolutePath` decode).
pub fn validate_absolute_path(value: &str) -> Result<(), String> {
    if value.starts_with('/')
        || (value.as_bytes().get(1) == Some(&b':')
            && value.as_bytes().get(2).map(|b| b.is_ascii_alphabetic()).unwrap_or(false))
        || value.starts_with("\\\\")
    {
        Ok(())
    } else {
        Err(format!("not an absolute path: {value}"))
    }
}

/// Branded project-relative path (TypeScript: `RelativePath`).
pub type RelativePath = String;

/// Validates a relative path; empty is allowed (it means the root itself).
pub fn validate_relative_path(value: &str) -> Result<(), String> {
    if value.starts_with('/') {
        Err(format!("not a relative path: {value}"))
    } else {
        Ok(())
    }
}

/// Non-negative integer (TypeScript: `NonNegativeInt`).
pub type NonNegativeInt = i64;

pub fn validate_non_negative_int(value: i64) -> Result<(), String> {
    if value >= 0 {
        Ok(())
    } else {
        Err(format!("must be >= 0, got {value}"))
    }
}

/// Strictly positive integer (TypeScript: `PositiveInt`).
pub type PositiveInt = i64;

pub fn validate_positive_int(value: i64) -> Result<(), String> {
    if value > 0 {
        Ok(())
    } else {
        Err(format!("must be > 0, got {value}"))
    }
}

/// Millisecond UTC timestamp rendered in the canonical ISO form
/// (TypeScript: `DateTimeUtcFromMillis`).
pub type DateTimeUtcFromMillis = i64;

/// Renders the timestamp the way the schema's encode step does:
/// `YYYY-MM-DDTHH:MM:SS.sssZ`.
pub fn format_utc(millis: i64) -> String {
    let secs = millis.div_euclid(1000);
    let ms = millis.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (hour, minute, second) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{ms:03}Z")
}

/// Days since 1970-01-01 to (year, month, day); Howard Hinnant's algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Marks a schema field as optional (TypeScript: `optional`). In Rust this is
/// `Option<T>`; the alias documents intent at parity call sites.
pub type Optional<T> = Option<T>;

/// Static schema metadata (TypeScript: `statics`): the type string plus
/// durability marker carried by every event definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statics {
    pub kind: &'static str,
    pub durability: Durability,
}

/// Event durability classes known to the bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Ephemeral,
    Durable,
}

/// Strips `readonly` from a nested type (TypeScript: `DeepMutable`).
///
/// The mapped-type machinery exists because TypeScript freezes shared
/// definitions and hands editors drafts. Rust ownership already distinguishes
/// shared immutable values from owned mutable ones, so the alias stands only
/// for parity with the TypeScript source: `DeepMutable<T>` reads as "an owned
/// copy of T the editor may change".
pub type DeepMutable<T> = T;
