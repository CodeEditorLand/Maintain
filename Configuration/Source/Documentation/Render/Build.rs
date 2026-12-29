//! # Documentation::Render::Build: One tree: its output directory removed, then one build.
//!
//! ## Contract
//!
//! - `Fn`: One tree: its output directory removed, then one build.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// One tree: its output directory removed, then one build.
pub fn Fn(
	LandRoot:&Path,
	Target:&Scope::Struct,
) -> Type<crate::Documentation::Render::Outcome::Struct> {
	crate::Documentation::Render::Clean::Fn(&Target.Directory)?;

	let Args:[&str; 4] = ["doc", "--no-deps", "--target-dir", Tree::Path];

	let Done = Run::Fn("cargo", &Args, &Target.Directory)?;

	match Done.Code {
		0 => Header::Fn(LandRoot, &Target.Directory)?,

		_ => {},
	}

	Ok(crate::Documentation::Render::Outcome::Struct {
		Name:Target.Name.clone(),

		Code:Done.Code,

		Stdout:Done.Stdout,

		Stderr:Done.Stderr,
	})
}

use std::{path::Path, sync::Arc};

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Documentation::{Header, Scope, Tree},
};
use ::Runtime::{
		Command::Run,
		Pool,
		Report::{self, Phase},
	};
