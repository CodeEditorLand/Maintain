//! # Manual::Run: the `Maintain Manual` command

use std::path::Path;

use crate::Manual::{Catalog::Fn as Build_Catalog, Write::Fn as Write};

/// Build the catalog, render every page and icon set, and write or check the
/// generated manual.
///
/// # Errors
///
/// Returns an error when the catalog, a page, the JSON index, an icon set or an
/// output file cannot be produced.
pub fn Fn(LandRoot:&Path, DryRun:bool, Check:bool) -> Result<bool, String> {

	let Catalog = Build_Catalog(LandRoot)?;

	let Changed = Write(LandRoot, &Catalog, DryRun, Check)?;

	let State = match (DryRun || Check, Changed) {
		(true, true) => "would change",

		(true, false) => "current",

		(false, true) => "updated",

		(false, false) => "current",
	};

	println!(
		"manual: {State} ({} profiles, {} flavors, {} shells, {} presets, {} icons) -> {}",

		Catalog.Profiles.len(),

		Catalog.Flavors.len(),

		Catalog.Shells.len(),

		Catalog.Presets.len(),

		Catalog.Icons.len(),

		LandRoot.join(crate::Manual::Paths::Root).display()
	);

	Ok(Changed)
}
