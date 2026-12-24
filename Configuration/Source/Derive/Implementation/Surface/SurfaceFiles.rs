//! # Derive::Implementation::Surface::SurfaceFiles: Every surface file under one directory, as `<Family>/<relative-stem>`.
//!
//! ## Contract
//!
//! - `Fn`: Every surface file under one directory, as `<Family>/<relative-stem>`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Surface::Walk::Fn as Walk;

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Every surface file under one directory, as `<Family>/<relative-stem>`.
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

	Ok(Out)
}
