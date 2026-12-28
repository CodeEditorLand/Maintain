//! # Derive::Implementation::Surface::SurfaceFiles: Every surface-root file under one directory, as `<Family>/<relative-stem>`.
//!
//! ## Contract
//!
//! - `Fn`: Every surface-root file under one directory, as
//!   `<Family>/<relative-stem>`; submodule leaves nested under a sibling `.rs`
//!   entry are dropped.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the
//!   shared contract.

/// Every surface-root file under one directory, as `<Family>/<relative-stem>`.
pub(crate) fn Fn(
	LandRoot:&Path,

	Directory:&str,

	Family:&str,
) -> Result<Vec<String>, String> {

	let Root = LandRoot.join(Directory);

	let mut Out:Vec<String> = Vec::new();

	Walk(&Root, &Root, Family, &mut Out)?;

	Out.sort();

	Out.dedup();

	Ok(Roots(Family, &Out))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Surface::{
	Roots::Fn as Roots,
	Walk::Fn as Walk,
};
