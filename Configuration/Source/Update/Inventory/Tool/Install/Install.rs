//! # Update::Inventory::Tool::Install::Install: Install

pub(crate) fn Fn(
	Package:&Package::Struct,

	LandRoot:&Path,

	DryRun:bool,
) -> Type<bool> {
	let Program =
		crate::Update::Inventory::Tool::Check::Head::Fn(&Package.Probe);

	if Command::Has::Fn(Program) {
		return Ok(true);
	}

	let Line = crate::Update::Inventory::Tool::Install::Preset::Fn(
		&Package.Installers,
	);

	if !Line.is_empty() {
		return crate::Update::Inventory::Tool::Install::Launch::Fn(
			&crate::Runtime::Shell::Resolve::Program::Fn(),
			&["-c", Line],
			LandRoot,
			Program,
			DryRun,
		);
	}

	match Package.Kind {
		Kind::Enum::NPMGlobal => {
			let Spec = format!("{}@{}", Package.Name, Package.Version);

			crate::Update::Inventory::Tool::Install::Launch::Fn(
				"pnpm",
				&["add", "-g", Spec.as_str()],
				LandRoot,
				Program,
				DryRun,
			)
		},

		Kind::Enum::Cargo => {
			crate::Update::Inventory::Tool::Install::Launch::Fn(
				"cargo",
				&[
					"install",
					"--locked",
					Package.Name.as_str(),
					"--version",
					Package.Version.as_str(),
				],
				LandRoot,
				Program,
				DryRun,
			)
		},

		Kind::Enum::System => Ok(false),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Runtime::{
		Command,
		Pool,
	},
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
