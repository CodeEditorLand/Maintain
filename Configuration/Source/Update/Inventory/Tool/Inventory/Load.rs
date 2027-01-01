//! # Update::Inventory::Tool::Inventory::Load: Read both inventory files under `Require/` into one requirement.

/// Read both inventory files under `Require/` into one requirement.
pub(crate) fn Fn(LandRoot: &Path) -> ErrorResultType<InventoryRequire> {
	let Base = LandRoot.join("Require");

	let Binaries = crate::Update::Inventory::Tool::Inventory::Read::Fn(
		&Base.join("Binaries.json"),
	)?;

	let Packages = crate::Update::Inventory::Tool::Inventory::Read::Fn(
		&Base.join("Packages.json"),
	)?;

	Ok(InventoryRequire {
		Binaries: Binaries.Binaries,
		Packages: Packages.Packages,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Update::Inventory::Require::{InventoryRequire, Kind};
