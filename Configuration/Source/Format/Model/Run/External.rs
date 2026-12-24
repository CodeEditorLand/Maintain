//! # Format::Model::Run::External: Hand each file to the program that owns its language.
//!
//! ## Contract
//!
//! - `Fn`: Hand each file to the program that owns its language.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared contract.

use std::path::{Path, PathBuf};

use crate::{
	Format::{
		Context::{Kind, Target, Tree},
		Model::{Outcome, Report, Show},
		Program::{Python, Rust, Shell, TypeScript},
		Rule::{Blank, Keys, LineEnding, Markdown},
	},
	Runtime::{Error::Result::Type, Pool},
};

/// Hand each file to the program that owns its language.
pub fn Fn(LandRoot:&Path, Targets:&[Target::Struct]) -> Type<()> {
	let Shells = crate::Format::Model::Run::Collect::Fn(Targets, Kind::Enum::Shell);

	let Scripts = crate::Format::Model::Run::Collect::Fn(Targets, Kind::Enum::Prettier);

	let Pythons = crate::Format::Model::Run::Collect::Fn(Targets, Kind::Enum::Python);

	let Crates = crate::Format::Model::Run::Collect::Fn(Targets, Kind::Enum::Rust);

	Shell::Fn(LandRoot, &Shells)?;

	TypeScript::Fn(LandRoot, &Scripts)?;

	Python::Fn(LandRoot, &Pythons)?;

	Rust::Fn(LandRoot, &Crates)
}
