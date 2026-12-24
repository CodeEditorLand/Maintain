//! # Codegen::Generator::Services::Read: read the authored Services manifest
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Manifest>`: read and parse the authored
//!   manifest; a missing or malformed file is `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not validate the manifest; `Check::Validate::Fn` owns validation.

/// Read the authored Services manifest.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is missing, unreadable or malformed.
pub fn Fn(LandRoot:&Path) -> Type<Manifest> {
	let Path = LandRoot.join(super::Constants::ManifestPath::Const);

	let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
		Enum::Manifest(format!("services manifest {}: {Cause}", Path.display()))
	})?;

	serde_json::from_str(&Text).map_err(|Cause| {
		Enum::Manifest(format!("services manifest {}: {Cause}", Path.display()))
	})
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

use super::Record::Manifest::Struct as Manifest;
