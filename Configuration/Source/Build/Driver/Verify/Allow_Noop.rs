//! # Build::Driver::Verify::Allow_Noop: The discard reasons the derived vocabulary names, sorted.

/// The discard reasons the derived vocabulary names, sorted.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the generated `DiscardVocabulary.rs` table is
/// missing or unreadable, does not parse or has no `REASONS` const.
pub(crate) fn Fn(LandRoot:&Path) -> ErrorResultType<Vec<String>> {

	let At = LandRoot.join(Discard);

	let Text =
		::DeriveTransport::Transport::Extract::Source::Read::Fn(LandRoot, Discard)?;

	let Rows = ::DeriveTransport::Transport::Extract::Source::Table::Fn(
		&Text, Discard, "REASONS",
	)
	.map_err(|Cause| RuntimeErrorEnum::Manifest(format!("{}: {Cause}", At.display())))?;

	let mut Reasons:Vec<String> =
		Rows.iter().filter_map(|Each| Each.get("Reason").cloned()).collect();

	Reasons.sort();

	Reasons.dedup();

	Ok(Reasons)
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Build::{
	Driver::Verify::{
		Discard::Const as Discard,
		Manifest::VerifyManifestRow as Manifest,
	},
};

use self::Fn as Allow_Noop;
