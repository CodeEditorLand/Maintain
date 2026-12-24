//! # Derive::Implementation::Read::JsonValue: Read one repository-relative JSON value.
//!
//! ## Contract
//!
//! - `Fn`: Read one repository-relative JSON value.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Read::Read::Fn as Read;

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read one repository-relative JSON value.
pub(crate) fn Fn(
	LandRoot:&Path,

	Relative:&str,
) -> Result<serde_json::Value, String> {
	let Text = Read(LandRoot, Relative)?;

	serde_json::from_str(&Text)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"))
}
