//! # DeriveSkyChannel::SkyChannel::Rows: derive the Sky channel rows from Mountain, Vine and Sky syntax
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Channel::ProjectChannelRow>>`: read the
//!   `DefineSkyEvents!` table for the variant-to-wire map, scan the Mountain
//!   and Vine Rust call sites through
//!   `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::Fn` with that table
//!   plus the `SendUserInterfaceRequest` helper scan (`RequestEmits::Fn`), scan
//!   the Sky TypeScript uses through
//!   `DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScript::Fn`, read each
//!   Rust file's `...::<Module>::Fn` helper references through
//!   `DeriveSkyChannel::SkyChannel::Extract::Helper::Helpers::Fn` and resolve
//!   them against the scanned files' module paths through
//!   `DeriveSkyChannel::SkyChannel::Extract::Helper::Resolve::Fn` so a live
//!   dispatcher caller is recorded in `EmittedFrom`, and join them with
//!   `DeriveSkyChannel::SkyChannel::Extract::Join::Fn`. `Emit::Rust::Fn`
//!   narrows a `format!("sky://...")` literal prefix (directly or through a
//!   local binding) to the suffix literals named in the module when any match a
//!   table wire, otherwise to every table wire that starts with it, resolves
//!   module-level `const` channels and `match` expressions whose arms name
//!   `sky://` wires, reads `SendNotification::Fn`/`RelayToSky::Fn` channel
//!   arguments, reads an `Emit*` helper's argument-1 channel (`EmitSky(handle,
//!   channel, payload)`) when argument 0 does not resolve, and resolves a
//!   `LogSkyEmit` channel bound by destructuring a tuple-returning helper in
//!   the same module (`let (Channel, Payload) = AlreadyOpenEvent(uri)`);
//!   `Join::Fn` lists each emitting file once per channel. A `//! ## Legacy`
//!   module contributes no rows, and a module-level `const EVENT` wire (a
//!   VSCodeAPI relay tile) contributes one row for that file.
//! - `MUST` every channel name come from parsed syntax or the event table,
//!   never from a regex over the file text (mechanism: the extract calls and
//!   `RequestEmits::Fn`'s `syn` parse).
//! - `MUST` keep the emitter files in scan order and return one row per channel
//!   with the listener flag from the Sky scan; the rows feed `Render::Fn`,
//!   `ChannelEvent::Rows::Fn` and `Warn::Fn`.
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` render or write; `Render::Fn` fills the template and
//!   `Sync::Run::Fn` owns the pre-render probe, dry-run and write decision.
//!
//! ## Limits
//!
//! - Does not prove a call site runs in the selected entry; a syntactic use is
//!   the evidence it records.
//! - `RequestEmits::Fn` resolves the `SendUserInterfaceRequest` channel
//!   argument only when it is a literal, a `SkyEvent::Enum::<Variant>.AsStr()`
//!   path or a local `let` binding to one of those; a parameter passed through
//!   another wrapper is invisible.
//! - A tuple-returning helper is resolved only when it is defined in the same
//!   module and its tuple is the block's last expression; a helper imported
//!   from another module or returning a named struct is invisible.
//! - A dynamically formatted channel is narrowed to the suffix literals named
//!   in the module (doc comments included) when any match a `SkyEvent` wire; a
//!   module with no matching suffix literal falls back to every `SkyEvent` wire
//!   sharing the literal prefix. A suffix supplied only by a caller is not
//!   recovered, so the prefix can over- or under-approximate the concrete
//!   channel.
//! - A helper reference resolves only when at least two module path segments
//!   suffix-match a scanned emitting file's path (after
//!   `Configuration/Source/`, without `.rs`, with `::` separators), longest
//!   suffix first; a reference through an alias, a shorter path, a module
//!   outside the scanned tree or a module whose only emits are legacy is
//!   invisible, while a function-pointer table entry or a path that never
//!   executes still counts as a caller.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: both sides of a channel are derived from their own syntax, so the
//! build can render the mirror without a human running a generator.

/// Derive the Sky channel rows from the Mountain, Vine and Sky syntax.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed or the event
/// table is empty.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Vec<Channel::ProjectChannelRow>> {
	// The listener scan matches the TypeScript property the code writes, so
	// resolve `SkyEvent.<Variant>` through the mirror's spelling; the Rust
	// scan resolves `SkyEvent::Enum::<Variant>` through the raw variant names.
	let Spelled = ::DeriveChannel::SkyEvent::Spelled::Fn(LandRoot)?;

	let Raw = ::DeriveChannel::SkyEvent::Raw::Fn(LandRoot)?;

	let MountainPaths = {
		let mut Paths = ::Runtime::Walk::Source::Fn(
			&LandRoot.join(super::Constants::Mountain::Const),
		);

		Paths.extend(::Runtime::Walk::Source::Fn(
			&LandRoot.join(super::Constants::Vine::Const),
		));

		Paths
	};

	// Each file is read and scanned on the pool; the per-file captures are
	// merged below in walk order, so each channel's emitter list keeps the
	// order the sequential scan produced.
	let MountainFound: Vec<(
		Vec<Emit::ProjectEmit>,
		Vec<crate::SkyChannel::Extract::Helper::Helper::HelperHelper>,
	)> = ::Runtime::Pool::Ordered::Fn::Fn(
		&MountainPaths,
		|At: &PathBuf| -> ErrorResultType<(
			Vec<Emit::ProjectEmit>,
			Vec<crate::SkyChannel::Extract::Helper::Helper::HelperHelper>,
		)> {
			if !matches!(
				Eliminate::Contract::Language::Of::Fn(At),
				Some(Eliminate::Contract::Language::ContractLanguage::Rust)
			) {
				return Ok((Vec::new(), Vec::new()));
			}

			let Text = ::Hosted::File::Reads::Read::Fn(At)
				.map_err(RuntimeErrorEnum::Manifest)?;

			let Relative = ::Spatial::Path::Relative_Or::Fn(LandRoot, At);

			let mut Emits = crate::SkyChannel::Extract::Emit::Rust::Fn(
				&Text, &Relative, &Raw,
			)
			.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))?;

			// `SendUserInterfaceRequest(Environment, EventName, Payload)` is
			// Mountain's shared request/reply emitter; its channel argument is
			// not named like an `Emit*` call, so record those sites here.
			Emits.extend(
				super::Support::RequestEmits::Fn(&Text, &Relative, &Raw)
					.map_err(|Each| RuntimeErrorEnum::Manifest(Each))?,
			);

			Ok((
				Emits,
				crate::SkyChannel::Extract::Helper::Helpers::Fn(
					&Text, &Relative,
				)
				.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))?,
			))
		},
	)?;

	let SkyPaths = ::Runtime::Walk::Source::Fn(
		&LandRoot.join(super::Constants::Sky::Const),
	);

	let SkyFound: Vec<Vec<Listen::ProjectListen>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&SkyPaths,
			move |At: &PathBuf| -> ErrorResultType<Vec<Listen::ProjectListen>> {
				match At.extension().and_then(|Each| Each.to_str()) {
					Some("ts") | Some("tsx") => {},

					_ => return Ok(Vec::new()),
				}

				crate::SkyChannel::Extract::Listen::TypeScript::Fn(
					&::Hosted::File::Reads::Read::Fn(At)
						.map_err(RuntimeErrorEnum::Manifest)?,
					&::Spatial::Path::Relative_Or::Fn(LandRoot, At),
					&Spelled,
				)
				.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))
			},
		)?;

	let Emits: Vec<Emit::ProjectEmit> =
		MountainFound.iter().flat_map(|(Each, _)| Each.clone()).collect();

	let Helpers: Vec<crate::SkyChannel::Extract::Helper::Helper::HelperHelper> =
		MountainFound.into_iter().flat_map(|(_, Each)| Each).collect();

	let Emits =
		crate::SkyChannel::Extract::Helper::Resolve::Fn(&Emits, &Helpers);

	let Listens: Vec<Listen::ProjectListen> =
		SkyFound.into_iter().flatten().collect();

	let mut Channels = crate::SkyChannel::Extract::Join::Fn(&Emits, &Listens);

	let DomMirrors = crate::SkyChannel::Extract::DomMirror::Fn(LandRoot)?;

	for Row in &mut Channels {
		Row.DomMirror = DomMirrors.get(&Row.Name).cloned().unwrap_or_default();
	}

	Ok(Channels)
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::SkyChannel::Project::{Channel, Emit, Listen};
