//! # Format::Model::Run::Filter: Keep only the passes `--Only` names, or every pass when it names none.
//!
//! ## Contract
//!
//! - `Fn`: Keep only the passes `--Only` names, or every pass when it names
//!   none.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Keep only the passes `--Only` names, or every pass when it names none.
pub fn Fn(Targets:&mut Vec<Target::Struct>, Only:Option<&[Kind::Enum]>) {
	let Only = M!(Let_Some(Only, Only, {
		return;
	}));

	Targets.retain(|Each| Only.contains(&Each.Kind));
}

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
