//! # Update::Inventory::Tool::Inventory::Load: Read both inventory files under `Require/` into one requirement.

/// Read both inventory files under `Require/` into one requirement.
pub(crate) fn Fn(LandRoot:&Path) -> Type<Struct> {
	let Base = LandRoot.join("Require");

	let Binaries = crate::Update::Inventory::Tool::Inventory::Read::Fn(
		&Base.join("Binaries.json"),
	)?;

	let Packages = crate::Update::Inventory::Tool::Inventory::Read::Fn(
		&Base.join("Packages.json"),
	)?;

	Ok(Struct { Binaries:Binaries.Binaries, Packages:Packages.Packages })
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
