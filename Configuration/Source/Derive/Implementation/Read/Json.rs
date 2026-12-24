//! # Derive::Implementation::Read::Json: Read one repository-relative JSON array.
//!
//! ## Contract
//!
//! - `Fn`: Read one repository-relative JSON array.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Read::Read::Fn as Read;

/// Read one repository-relative JSON array.
pub(crate) fn Fn<T:serde::de::DeserializeOwned>(
	LandRoot:&Path,

	Relative:&str,
) -> Result<Vec<T>, String> {
	let Text = Read(LandRoot, Relative)?;

	serde_json::from_str(&Text)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"))
}
