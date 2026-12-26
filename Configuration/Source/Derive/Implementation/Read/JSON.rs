//! # Derive::Implementation::Read::JSON: Read one repository-relative JSON array.
//!
//! ## Contract
//!
//! - `Fn`: Read one repository-relative JSON array.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// Read one repository-relative JSON array.
pub(crate) fn Fn<T:serde::de::DeserializeOwned>(
	LandRoot:&Path,

	Relative:&str,
) -> Result<Vec<T>, String> {

	serde_json::from_str(&Read(LandRoot, Relative)?)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Read::Read::Fn as Read;
