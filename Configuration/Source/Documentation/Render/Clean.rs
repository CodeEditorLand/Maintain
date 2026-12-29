//! # Documentation::Render::Clean: Remove one tree's output directory, so the build starts from nothing.
//!
//! ## Contract
//!
//! - `Fn`: Remove one tree's output directory, so the build starts from
//!   nothing.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// Remove one tree's output directory, so the build starts from nothing.
pub fn Fn(Directory:&Path) -> Type<()> {
	let Doc = Directory.join(Tree::Path).join("doc");

	match Doc.is_dir() {
		true => std::fs::remove_dir_all(&Doc)?,

		false => {},
	}

	Ok(())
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
