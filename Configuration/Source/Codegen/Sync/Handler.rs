//! # Codegen::Sync::Handler: the Mountain handler registry from Derive::Handler
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: walk the Mountain handler tree,
//!   read every `pub async fn handle_*` symbol through
//!   `Derive::Handler::Extract`, sort the rows by wire name and render the
//!   tab-indented JSON registry.
//! - `MUST` derive the rows from `Derive::Handler::Extract`, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` fail on an ARRT module whose wire has no unique vocabulary/channel
//!   match and no `Derive::Handler::Override` row (mechanism: the one
//!   `Extract::Join` call).
//! - `MUST` sort by `WireName` so the output is independent of walk order
//!   (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The ARRT wire name resolves through `Store::Vocabulary::IPC` and
//!   `Common::IPC::Channel` by normalised module name; a module with no unique
//!   match MUST have an explicit `Derive::Handler::Override` row, and a module
//!   with neither fails generation instead of keeping a path-derived wire.
//! - Does not verify the router dispatches a derived wire name.
//!
//! Because: the registry is a projection of one derived fact family, so the
//! build can derive it instead of a human running a scan.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{
	Derive::Handler::Project::Handler as Record,
	Runtime::Error::{Enum, Result::Type},
};

/// The directory the IPC handlers live in.
const Source:&str =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

/// The generated handler registry.
const Destination:&str =
	"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json";

/// The vocabulary table the ARRT handler wires resolve against.
const Vocabulary:&str = "Substrate/Store/Source/Vocabulary.rs";

/// The channel table the ARRT handler wires resolve against.
const Channel:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// The generator address the registry document names.
const Producer:&str = "Element/Maintain/Configuration/Source/Codegen/Sync.rs";

/// The registry document, in the order the Node script wrote it.
#[derive(Debug, Serialize)]
struct Catalog<'a> {
	/// The generator that wrote this file, so a reader knows its source
	/// without trusting a comment elsewhere.
	Source:&'static str,

	/// The number of handler rows.
	Total:usize,

	/// The handler rows in wire-name order.
	Handlers:&'a [Record::Struct],
}

/// Render the handler registry from the derived handler facts.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a handler file cannot be read or parsed, or
/// when the document cannot be serialised.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let Directory = LandRoot.join(Source);

	let Paths = super::Walk::Fn(&Directory);

	let Wires = crate::Derive::Handler::Extract::Wires(
		&super::Read::Fn(&LandRoot.join(Vocabulary))?,
		&super::Read::Fn(&LandRoot.join(Channel))?,
	);

	// Every file is its own read and parse, so the scan runs on the pool and
	// the handler list is merged in walk order before the stable sort.
	let PerFile:Vec<Vec<Record::Struct>> = crate::Runtime::Pool::Fn(
		&Paths,
		|At:&PathBuf| -> Type<Vec<Record::Struct>> {
			if !matches!(
				Eliminate::Language::Of(At),
				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok(Vec::new());
			}

			crate::Derive::Handler::Extract::Join(
				&super::Read::Fn(At)?,
				&super::Relative::Fn(LandRoot, At),
				&Wires,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))
		},
	)?;

	let mut Found:Vec<Record::Struct> = PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| Left.WireName.cmp(&Right.WireName));

	Ok(super::Artefact {
		Path:LandRoot.join(Destination),
		Text:Render(&Found)?,
	})
}

/// Render the handler registry as tab-indented JSON.
fn Render(Found:&[Record::Struct]) -> Type<String> {
	let Document =
		Catalog { Handlers:Found, Source:Producer, Total:Found.len() };

	let Text = Tabular::JSON::Tabbed(&Document)
		.map_err(|Cause| Enum::Manifest(Cause))?;

	let mut Builder = Hosted::Text::Builder::New();

	Builder.Line(&Text);

	Ok(Builder.Finish())
}
