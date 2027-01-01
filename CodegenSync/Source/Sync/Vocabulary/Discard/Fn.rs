//! # CodegenSync::Sync::Vocabulary::Discard::Fn: render the discard vocabulary from the derived acknowledgement facts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: walk the Mountain
//!   handler tree, read every intentional null acknowledgement through
//!   `DeriveDiscard::Discard::Extract::Fn::Fn`, sort the rows by (Reason, File)
//!   and render the typed Rust `DiscardVocabulary.rs` table.
//! - `MUST` derive the rows from `DeriveDiscard::Discard::Extract::Fn::Fn`,
//!   never from a regex over the file text (mechanism: the one extract call).
//! - `MUST` sort by `Reason` then `File` so the output is independent of walk
//!   order (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Recognises only `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))`
//!   and `Discard::Ack::Fn(Reason::New("..."))` call sites, including those
//!   inside macro token streams; a reason built from a constant or a `format!`
//!   yields no row.
//! - Does not verify the router dispatches the command that reaches an
//!   acknowledgement.

/// Render the discard vocabulary from the derived acknowledgement facts.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a handler file cannot be read or parsed.
pub fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<super::super::super::Artefact::SyncArtefact> {
	let Directory =
		LandRoot.join(::DeriveChannel::SkyEvent::Constants::Source::Const);

	let Paths = ::Runtime::Walk::Source::Fn(&Directory);

	// Every file is its own read and parse, so the scan runs on the pool and
	// the acknowledgement list is merged in walk order before the stable sort.
	let PerFile: Vec<Vec<Record::ProjectRecordRow>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Paths,
			|At: &PathBuf| -> ErrorResultType<Vec<Record::ProjectRecordRow>> {
				if !matches!(
					Eliminate::Contract::Language::Of::Fn(At),
					Some(Eliminate::Contract::Language::ContractLanguage::Rust)
				) {
					return Ok(Vec::new());
				}

				::DeriveDiscard::Discard::Extract::Fn::Fn(
					&super::super::super::Read::Fn(At)?,
					&::Spatial::Path::Relative_Or::Fn(LandRoot, At),
				)
				.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))
			},
		)?;

	let mut Found: Vec<Record::ProjectRecordRow> =
		PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| {
		Left.Reason.cmp(&Right.Reason).then_with(|| Left.File.cmp(&Right.File))
	});

	Ok(super::super::super::Artefact::SyncArtefact {
		Path: LandRoot.join(super::Constants::Destination::Const),
		Text: super::Render::Fn(&Found)?,
	})
}

use std::path::{Path, PathBuf};

use ::DeriveDiscard::Discard::Project::Record;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
