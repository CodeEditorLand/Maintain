//! # Format::Model::Run::Merge: Combine two outcomes of the same file: changed if either changed.
//!
//! ## Contract
//!
//! - `Fn`: Combine two outcomes of the same file: changed if either changed.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Combine two outcomes of the same file: changed if either changed.
pub fn Fn(A:Outcome::Struct, B:Outcome::Struct) -> Outcome::Struct {
	Outcome::Struct {
		Changed:A.Changed || B.Changed,

		Kind:B.Kind,

		Path:B.Path.clone(),

		Skipped:A.Skipped && B.Skipped,
	}
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Context::Tree,
		Kind,
		Model::{Report, Show},
		Outcome,
		Program::{Python, Rust, Shell, TypeScript},
		Rule::{Blank, Keys, LineEnding, Markdown},
		Target,
	},
};
use ::Runtime::Pool;
