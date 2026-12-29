//! # Documentation::Render::Split: The Element trees, and the workspace tree when the pass covers it.
//!
//! ## Contract
//!
//! - `Fn`: The Element trees, and the workspace tree when the pass covers it.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// The Element trees, and the workspace tree when the pass covers it.
pub fn Fn(
	Targets:&[Scope::Struct],
) -> (Vec<Scope::Struct>, Option<Scope::Struct>) {
	let mut Elements:Vec<Scope::Struct> = Vec::new();

	let mut Alone:Option<Scope::Struct> = None;

	for Each in Targets {
		match Each.Name.as_str() {
			crate::Documentation::Render::Aggregate::Const => {
				Alone = Some(Each.clone())
			},

			_ => Elements.push(Each.clone()),
		}
	}

	(Elements, Alone)
}

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Documentation::{Header, Scope, Tree},
};
use ::Runtime::{
		Command::Run,
		Pool,
		Report::{self, Phase},
	};
