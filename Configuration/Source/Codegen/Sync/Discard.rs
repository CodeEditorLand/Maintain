//! # Codegen::Sync::Discard: the discard vocabulary from Derive::Discard
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: walk the Mountain handler tree,
//!   read every intentional null acknowledgement through
//!   `Derive::Discard::Extract`, sort the rows by (Reason, File) and render the
//!   tab-indented JSON vocabulary.
//! - `MUST` derive the rows from `Derive::Discard::Extract`, never from a
//!   regex over the file text (mechanism: the one extract call).
//! - `MUST` sort by `Reason` then `File` so the output is independent of walk
//!   order (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Recognises only `Discard::Ack(Reason::New("..."))` call sites, including
//!   those inside macro token streams; a reason built from a constant or a
//!   `format!` yields no row.
//! - Does not verify the router dispatches the command that reaches an
//!   acknowledgement.
//!
//! Because: the vocabulary is a projection of one derived fact family, so the
//! build can derive it instead of a human running a scan.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{
	Derive::Discard::Project::Record,
	Runtime::Error::{Enum, Result::Type},
};

/// The directory the IPC handlers live in.
const Source:&str =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

/// The generated discard vocabulary.
const Destination:&str =
	"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.json";

/// The generator address the vocabulary document names.
const Producer:&str = "Element/Maintain/Configuration/Source/Codegen/Sync.rs";

/// The vocabulary document, in the order the Node script wrote it.
#[derive(Debug, Serialize)]
struct Catalog<'a> {
	/// The generator that wrote this file, so a reader knows its source
	/// without trusting a comment elsewhere.
	Source:&'static str,

	/// The number of acknowledgement rows.
	Total:usize,

	/// The acknowledgement rows in (Reason, File) order.
	Reasons:&'a [Record::Struct],
}

/// Render the discard vocabulary from the derived acknowledgement facts.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a handler file cannot be read or parsed, or
/// when the document cannot be serialised.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let Directory = LandRoot.join(Source);

	let Paths = super::Walk::Fn(&Directory);

	// Every file is its own read and parse, so the scan runs on the pool and
	// the acknowledgement list is merged in walk order before the stable sort.
	let PerFile:Vec<Vec<Record::Struct>> = crate::Runtime::Pool::Fn(
		&Paths,
		|At:&PathBuf| -> Type<Vec<Record::Struct>> {
			if !matches!(
				Eliminate::Language::Of(At),
				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok(Vec::new());
			}

			let Text = super::Read::Fn(At)?;

			let Path = super::Relative::Fn(LandRoot, At);

			crate::Derive::Discard::Extract::Fn(&Text, &Path)
				.map_err(|Each| Enum::Manifest(Each.join("; ")))
		},
	)?;

	let mut Found:Vec<Record::Struct> = PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| {
		Left.Reason
			.cmp(&Right.Reason)
			.then_with(|| Left.File.cmp(&Right.File))
	});

	let Text = Render(&Found)?;

	Ok(super::Artefact { Path:LandRoot.join(Destination), Text })
}

/// Render the discard vocabulary as tab-indented JSON.
fn Render(Found:&[Record::Struct]) -> Type<String> {
	let Document =
		Catalog { Reasons:Found, Source:Producer, Total:Found.len() };

	let Text = Tabular::JSON::Tabbed(&Document)
		.map_err(|Cause| Enum::Manifest(Cause))?;

	let mut Builder = Hosted::Text::Builder::New();

	Builder.Line(&Text);

	Ok(Builder.Finish())
}
