//! # CodegenSync::Sync::Vocabulary::Handler::Fn: render the handler registry from the derived handler facts
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: walk the Mountain
//!   handler tree, read every handler export (`pub async fn handle_*`, and the
//!   ARRT `pub [async] fn Fn` / `Route` exports classified by
//!   dispatcher-derived pins and vocabulary/channel resolution) through
//!   `DeriveHandler::Handler::Extract::Read::Join::Fn`, validate the derived
//!   module rows through `Handler::ModuleSchema`, sort the rows by wire name
//!   and render the typed Rust `HandlerRegistry.rs` table.
//! - `MUST` derive the rows from
//!   `DeriveHandler::Handler::Extract::Read::Join::Fn`, never from a regex over
//!   the file text (mechanism: the one extract call).
//! - `MUST` fail on a dispatched ARRT module whose wire is ambiguous or has no
//!   exact wire and no vocabulary/channel match (mechanism:
//!   `WireTable::Derived`).
//! - `MUST` sort by `WireName` so the output is independent of walk order
//!   (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The ARRT wire name resolves through dispatcher-derived pins
//!   (`Extract::Record::Dispatch::Pins`) first, then
//!   `Store::Foundation::Vocabulary::IPC` and `Common::IPC::Channel` by
//!   normalised module name; a module exporting `Fn`/`Route` that is neither
//!   pinned nor resolvable is a derived helper leaf (no hand skip table).
//! - Does not verify the router dispatches a derived wire name.

/// Render the handler registry from the derived handler facts.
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

	let Vocabulary_Text = super::super::super::Read::Fn(
		&LandRoot.join(super::Constants::Vocabulary::Const),
	)?;

	let Channel_Text = super::super::super::Read::Fn(
		&LandRoot.join(super::Constants::Channel::Const),
	)?;

	let Dispatcher_Path = LandRoot
		.join(::DeriveHandler::Handler::Extract::Record::Dispatch::Dispatcher);

	let Dispatcher_Text =
		std::fs::read_to_string(&Dispatcher_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"handler: cannot read `{}`: {Why}",
				Dispatcher_Path.display()
			))
		})?;

	let Wires = ::DeriveHandler::Handler::Extract::Record::WireTable::Derived(
		&Vocabulary_Text,
		&Channel_Text,
		&Dispatcher_Text,
		&Directory,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	// Every file is its own read and parse, so the scan runs on the pool and
	// the handler list is merged in walk order before the stable sort.
	let PerFile: Vec<Vec<Record::ProjectHandlerRow>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Paths,
			|At: &PathBuf| -> ErrorResultType<Vec<Record::ProjectHandlerRow>> {
				if !matches!(
					Eliminate::Contract::Language::Of::Fn(At),
					Some(Eliminate::Contract::Language::ContractLanguage::Rust)
				) {
					return Ok(Vec::new());
				}

				::DeriveHandler::Handler::Extract::Read::Join::Fn(
					&super::super::super::Read::Fn(At)?,
					&::Spatial::Path::Relative_Or::Fn(LandRoot, At),
					&Wires,
				)
				.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))
			},
		)?;

	let mut Found: Vec<Record::ProjectHandlerRow> =
		PerFile.into_iter().flatten().collect();

	Found.sort_by(|Left, Right| Left.WireName.cmp(&Right.WireName));

	let Module_Rows = super::ModuleSchema::Rows(
		&Found,
		::DeriveHandler::Handler::Extract::Record::Dispatch::Dispatcher,
	);

	super::ModuleSchema::Validate_Rows(&Module_Rows)
		.map_err(RuntimeErrorEnum::Manifest)?;

	let Owners = super::super::WireOwner::Fn::Fn(LandRoot, &Found)?;

	Ok(super::super::super::Artefact::SyncArtefact {
		Path: LandRoot.join(super::Constants::Destination::Const),
		Text: super::Render::Fn(&Found, &Owners)?,
	})
}

use std::path::{Path, PathBuf};

use ::DeriveHandler::Handler::Project::Handler as Record;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
