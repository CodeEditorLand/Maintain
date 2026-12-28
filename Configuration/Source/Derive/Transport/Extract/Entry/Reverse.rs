//! # Derive::Transport::Extract::Entry::Reverse: Read the generated reverse route rows through OXC.
//!
//! ## Contract
//!
//! - `Fn`: read the generated reverse route rows through OXC.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the generated reverse route rows through OXC.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the table is unreadable, does not parse or
/// misses a row field.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Reverse>> {

	let Text = Read(LandRoot, ReversePath)?;

	Parse::Fn::Fn(&Text, ReversePath, ReverseExtractor).map_err(|Errors| {
		Enum::Manifest(format!("transport: {}", Errors.join("; ")))
	})
}

use std::path::Path;

use crate::{
	Derive::{
		Editor::Parse,
		Transport::Extract::{
			Path::Reverse::Const as ReversePath,
			Record::{
				Reverse::Struct as Reverse,
				ReverseExtractor::Struct as ReverseExtractor,
			},
			Source::Read::Fn as Read,
		},
	},
	Runtime::Error::{Enum, Result::Type},
};
