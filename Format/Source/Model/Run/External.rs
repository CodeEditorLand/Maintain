//! # Format::Model::Run::External: Hand each file to the program that owns its language.
//!
//! ## Contract
//!
//! - `Fn`: Hand each file to the program that owns its language.
//!
//! ## Limits
//!
//! - The four programs write their targets directly; this leaf takes no
//!   backup. The caller (`Model::Run::Fn`) snapshots parser-scanned non-test
//!   targets through `Integrity::Backup::Take` before this pass, and restores
//!   them when the pass fails or `Scan::Targets` refuses the rewritten output.
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Hand each file to the program that owns its language.
pub fn Fn(LandRoot: &Path, Targets: &[Target::Struct]) -> ErrorResultType<()> {
	let Shells =
		crate::Model::Run::Collect::Fn(Targets, Kind::FormatKindEnum::Shell);

	let Scripts =
		crate::Model::Run::Collect::Fn(Targets, Kind::FormatKindEnum::Prettier);

	let Pythons =
		crate::Model::Run::Collect::Fn(Targets, Kind::FormatKindEnum::Python);

	let Crates =
		crate::Model::Run::Collect::Fn(Targets, Kind::FormatKindEnum::Rust);

	Shell::Fn(LandRoot, &Shells)?;

	TypeScript::Fn(LandRoot, &Scripts)?;

	Python::Fn(LandRoot, &Pythons)?;

	Rust::Fn(LandRoot, &Crates)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Kind,
	Program::{Python, Rust, Shell, TypeScript},
	Target,
};
