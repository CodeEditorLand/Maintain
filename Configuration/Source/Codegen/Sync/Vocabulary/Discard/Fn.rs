//! # Codegen::Sync::Vocabulary::Discard::Fn: render the discard vocabulary from the derived acknowledgement facts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: walk the Mountain handler
//!   tree, read every intentional null acknowledgement through
//!   `Derive::Discard::Extract::Fn::Fn`, sort the rows by (Reason, File) and
//!   render the typed Rust `DiscardVocabulary.rs` table.
//! - `MUST` derive the rows from `Derive::Discard::Extract::Fn::Fn`, never from
//!   a regex over the file text (mechanism: the one extract call).
//! - `MUST` sort by `Reason` then `File` so the output is independent of walk
//!   order (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Recognises only `Discard::Ack::Fn(Reason::Struct::New("..."))` and
//!   `Discard::Ack::Fn(Reason::New("..."))` call sites, including those inside
//!   macro token streams; a reason built from a constant or a `format!` yields
//!   no row.
//! - Does not verify the router dispatches the command that reaches an
//!   acknowledgement.

/// Render the discard vocabulary from the derived acknowledgement facts.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a handler file cannot be read or parsed.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {
	let Directory = LandRoot.join(super::Constants::Source::Const);

	let Paths = super::super::super::Walk::Fn::Fn(&Directory);

	// Every file is its own read and parse, so the scan runs on the pool and
	// the acknowledgement list is merged in walk order before the stable sort.
	let PerFile:Vec<Vec<Record::Struct>> =
		crate::Runtime::Pool::Ordered::Fn::Fn(
			&Paths,
			|At:&PathBuf| -> Type<Vec<Record::Struct>> {
				if !matches!(
					Eliminate::Contract::Language::Of::Fn(At),
					Some(Eliminate::Contract::Language::Enum::Rust)
				) {
					return Ok(Vec::new());
				}

				::Derive::Discard::Extract::Fn::Fn(
					&super::super::super::Read::Fn(At)?,
					&super::super::super::Relative::Fn(LandRoot, At),
				)
				.map_err(|Each| Enum::Manifest(Each.join("; ")))
			},
		)?;

	let mut Found:Vec<Record::Struct> = PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| {
		Left.Reason.cmp(&Right.Reason).then_with(|| Left.File.cmp(&Right.File))
	});

	Ok(super::super::super::Artefact::Struct {
		Path:LandRoot.join(super::Constants::Destination::Const),
		Text:super::Render::Fn(&Found)?,
	})
}

use std::path::{Path, PathBuf};
use ::Derive::Discard::Project::Record;
use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
