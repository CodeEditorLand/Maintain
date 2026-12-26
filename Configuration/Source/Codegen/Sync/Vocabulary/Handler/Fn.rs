//! # Codegen::Sync::Vocabulary::Handler::Fn: render the handler registry from the derived handler facts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: walk the Mountain handler
//!   tree, read every handler export (`pub async fn handle_*`, and the ARRT
//!   `pub [async] fn Fn` / `Route` exports outside the helper skip table)
//!   through `Derive::Handler::Extract::Read::Join::Fn`, sort the rows by wire
//!   name and render the tab-indented JSON registry.
//! - `MUST` derive the rows from `Derive::Handler::Extract::Read::Join::Fn`,
//!   never from a regex over the file text (mechanism: the one extract call).
//! - `MUST` fail on an ARRT module whose wire has no unique vocabulary/channel
//!   match and no `Derive::Handler::Override` row (mechanism: the one
//!   `Extract::Join::Fn` call).
//! - `MUST` sort by `WireName` so the output is independent of walk order
//!   (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The ARRT wire name resolves through `Store::Foundation::Vocabulary::IPC`
//!   and `Common::IPC::Channel` by normalised module name; a module with no
//!   unique match MUST have an explicit `Derive::Handler::Override` row, and a
//!   module with neither fails generation instead of keeping a path-derived
//!   wire.
//! - Does not verify the router dispatches a derived wire name.

/// Render the handler registry from the derived handler facts.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a handler file cannot be read or parsed, or
/// when the document cannot be serialised.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {

	let Directory = LandRoot.join(super::Constants::Source::Const);

	let Paths = super::super::super::Walk::Fn::Fn(&Directory);

	let Wires = crate::Derive::Handler::Extract::Record::WireTable::Fn(
		&super::super::super::Read::Fn(
			&LandRoot.join(super::Constants::Vocabulary::Const),
		)?,

		&super::super::super::Read::Fn(
			&LandRoot.join(super::Constants::Channel::Const),
		)?,
	);

	// Every file is its own read and parse, so the scan runs on the pool and
	// the handler list is merged in walk order before the stable sort.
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

				crate::Derive::Handler::Extract::Read::Join::Fn(
					&super::super::super::Read::Fn(At)?,

					&super::super::super::Relative::Fn(LandRoot, At),

					&Wires,
				)
				.map_err(|Each| Enum::Manifest(Each.join("; ")))
			},
		)?;

	let mut Found:Vec<Record::Struct> = PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| Left.WireName.cmp(&Right.WireName));

	Ok(super::super::super::Artefact::Struct {
		Path:LandRoot.join(super::Constants::Destination::Const),
		Text:super::Render::Fn(&Found)?,
	})
}

use std::path::{Path, PathBuf};

use crate::{
	Derive::Handler::Project::Handler as Record,
	Runtime::Error::{Enum, Result::Type},
};
