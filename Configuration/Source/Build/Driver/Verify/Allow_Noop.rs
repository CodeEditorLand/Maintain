//! # Build::Driver::Verify::Allow_Noop: The discard reasons the derived vocabulary names, sorted.

/// The discard reasons the derived vocabulary names, sorted.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the generated `DiscardVocabulary.rs` table is
/// missing or unreadable, does not parse or has no `REASONS` const.
pub(crate) fn Fn(LandRoot:&Path) -> Type<Vec<String>> {
	let At = LandRoot.join(Discard);

	let Text =
		crate::Derive::Transport::Extract::Source::Read::Fn(LandRoot, Discard)?;

	let Rows = crate::Derive::Transport::Extract::Source::Table::Fn(
		&Text, Discard, "REASONS",
	)
	.map_err(|Cause| Enum::Manifest(format!("{}: {Cause}", At.display())))?;

	let mut Reasons:Vec<String> =
		Rows.iter().filter_map(|Each| Each.get("Reason").cloned()).collect();

	Reasons.sort();

	Reasons.dedup();

	Ok(Reasons)
}

use std::{collections::HashMap, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Driver::Verify::{
			Body::Struct as Body,
			Destination::Const as Destination,
			Discard::Const as Discard,
			IPC::Struct as IPC,
			Manifest::Struct as Manifest,
			Producer::Const as Producer,
			Resources::Struct as Resources,
		},
		Resolution::Route::Table::Route_Row::Struct,
	},
};
use self::Fn as Allow_Noop;
