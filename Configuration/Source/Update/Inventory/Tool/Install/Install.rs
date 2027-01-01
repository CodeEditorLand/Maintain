//! # Update::Inventory::Tool::Install::Install: Install

pub(crate) fn Fn(
	Package:&Package::RequirePackage,

	LandRoot:&Path,

	DryRun:bool,
) -> ErrorResultType<bool> {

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
			&::Runtime::Shell::Resolve::Program::Fn(),

			&["-c", Line],

			LandRoot,

			Program,

			DryRun,
		);
	}

	match Package.Kind {
		Kind::RequireKindEnum::NPMGlobal => {
			let Spec = format!("{}@{}", Package.Name, Package.Version);

			crate::Update::Inventory::Tool::Install::Launch::Fn(
				"pnpm",

				&["add", "-g", Spec.as_str()],

				LandRoot,

				Program,

				DryRun,
			)
		},

		Kind::RequireKindEnum::Cargo => {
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

		Kind::RequireKindEnum::System => Ok(false),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Runtime::Command;

use crate::Update::Inventory::Require::{
	Kind,
	Package,
	InventoryRequire,
};
