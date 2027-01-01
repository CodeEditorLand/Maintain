//! # CodegenSync::Sync::Read: read one source file or fail naming it
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Type<String>`: read `At` as UTF-8 text; a read failure is
//!   `Enum::Manifest` naming `At` and the cause.
//! - `MUST` refuse an unreadable file rather than treat it as empty (mechanism:
//!   `fs::read_to_string` mapped to `Enum::Manifest`).
//!
//! ## Limits
//!
//! - Does not distinguish `NotFound` from another read error; a generator's
//!   source is required, so both are refusals.
//!
//! Because: a scan that treats a read failure as an empty catalog reports a
//! shorter set and the drift check passes on a lie.

/// Read one required source file.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the path when it cannot be read.
pub fn Fn(At: &Path) -> ErrorResultType<String> {
	fs::read_to_string(At).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
