//! # Format::Model::Run::Collect: The paths of one pass, in walk order.
//!
//! ## Contract
//!
//! - `Fn`: The paths of one pass, in walk order.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// The paths of one pass, in walk order.
pub fn Fn(Targets:&[Target::Struct], Pass:Kind::Enum) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Targets {
		if Each.Kind == Pass {
			Out.push(Each.Path.clone());
		}
	}

	Out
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
