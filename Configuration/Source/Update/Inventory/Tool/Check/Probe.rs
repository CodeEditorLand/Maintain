//! # Update::Inventory::Tool::Check::Probe: One entry's presence, version and installer, asked of the seam.

/// One entry's presence, version and installer, asked of the seam.
pub(crate) fn Fn(
	Name:&str,

	Args:&[String],

	Why:&str,

	Installers:&BBTreeMap<String, String>,
) -> Status::Struct {
	let Program = crate::Update::Inventory::Tool::Check::Head::Fn(Args);

	let Rest:Vec<&str> =
		Args.iter().skip(1).map(|Each| Each.as_str()).collect();

	let Present = Command::Has::Fn(Program);

	let Version = match Present {
		true => Command::Version::Fn(Program, &Rest),

		false => String::new(),
	};

	Status::Struct {
		Install:crate::Update::Inventory::Tool::Install::Preset::Fn(Installers)
			.to_string(),

		Name:Name.to_string(),

		Present,

		Version,

		Why:Why.to_string(),
	}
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
