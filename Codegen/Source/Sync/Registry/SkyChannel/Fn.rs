//! # Codegen::Sync::Registry::SkyChannel::Fn: render the Sky channel mirror and return the channel rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Output::Struct>`: read the `DefineSkyEvents!`
//!   table for the variant-to-wire map, scan the Mountain and Vine Rust call
//!   sites through `Derive::SkyChannel::Extract::Emit::Rust::Fn` with that
//!   table plus the `SendUserInterfaceRequest` helper scan
//!   (`RequestEmits::Fn`), scan the Sky TypeScript uses through
//!   `Derive::SkyChannel::Extract::Listen::TypeScript::Fn`, read each Rust
//!   file's `...::<Module>::Fn` helper references through
//!   `Derive::SkyChannel::Extract::Helper::Helpers::Fn` and resolve them
//!   against the scanned files' module paths through
//!   `Derive::SkyChannel::Extract::Helper::Resolve::Fn` so a live dispatcher
//!   caller is recorded in `EmittedFrom`, join them with
//!   `Derive::SkyChannel::Extract::Join::Fn`, and render `SkyChannels.ts`.
//!   `Emit::Rust::Fn` narrows a `format!("sky://...")` literal prefix (directly
//!   or through a local binding) to the suffix literals named in the module
//!   when any match a table wire, otherwise to every table wire that starts
//!   with it, resolves module-level `const` channels and `match` expressions
//!   whose arms name `sky://` wires, reads
//!   `SendNotification::Fn`/`RelayToSky::Fn` channel arguments, reads an
//!   `Emit*` helper's argument-1 channel (`EmitSky(handle, channel, payload)`)
//!   when argument 0 does not resolve, and resolves a `LogSkyEmit` channel
//!   bound by destructuring a tuple-returning helper in the same module (`let
//!   (Channel, Payload) = AlreadyOpenEvent(uri)`); `Join::Fn` lists each
//!   emitting file once per channel. A `//! ## Legacy` module contributes no
//!   rows, and a module-level `const EVENT` wire (a VSCodeAPI relay tile)
//!   contributes one row for that file.
//! - `MUST` every channel name come from parsed syntax or the event table,
//!   never from a regex over the file text (mechanism: the extract calls and
//!   `RequestEmits::Fn`'s `syn` parse).
//! - `MUST` render through the sibling `SkyChannels.ts` template and
//!   `Render::Template::Fill`: a shared segment pool over the `EmittedFrom`
//!   paths, one path table of segment indices, the channel name tuple and
//!   positional rows decoded at load by `DecodeSkyChannelRow`. `SkyChannelName`
//!   derives from the generated name tuple instead of a second generated
//!   union, and the exported rows keep their names, emitter paths, listener
//!   flags and order.
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Output::Struct` holding the `Artefact`).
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

/// Render the Sky channel mirror and return the channel rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed, the event
/// table is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Output::Struct> {
	// The listener scan matches the TypeScript property the code writes, so
	// resolve `SkyEvent.<Variant>` through the mirror's spelling; the Rust
	// scan resolves `SkyEvent::Enum::<Variant>` through the raw variant names.
	let Spelled = super::super::SkyEvent::Spelled::Fn(LandRoot)?;

	let Raw = super::super::SkyEvent::Raw::Fn(LandRoot)?;

	let MountainPaths = {
		let mut Paths = super::super::super::Walk::Fn::Fn(
			&LandRoot.join(super::Support::Constants::Mountain::Const),
		);

		Paths.extend(super::super::super::Walk::Fn::Fn(
			&LandRoot.join(super::Support::Constants::Vine::Const),
		));

		Paths
	};

	// Each file is read and scanned on the pool; the per-file captures are
	// merged below in walk order, so each channel's emitter list keeps the
	// order the sequential scan produced.
	let MountainFound:Vec<(
		Vec<Emit::Struct>,
		Vec<::Derive::SkyChannel::Extract::Helper::Helper::Struct>,
	)> = ::Runtime::Pool::Ordered::Fn::Fn(
		&MountainPaths,
		|At:&PathBuf| -> Type<(
			Vec<Emit::Struct>,
			Vec<::Derive::SkyChannel::Extract::Helper::Helper::Struct>,
		)> {
			if !matches!(
				Eliminate::Contract::Language::Of::Fn(At),
				Some(Eliminate::Contract::Language::Enum::Rust)
			) {
				return Ok((Vec::new(), Vec::new()));
			}

			let Text = super::super::super::Read::Fn(At)?;

			let Relative = super::super::super::Relative::Fn(LandRoot, At);

			let mut Emits = ::Derive::SkyChannel::Extract::Emit::Rust::Fn(
				&Text, &Relative, &Raw,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

			// `SendUserInterfaceRequest(Environment, EventName, Payload)` is
			// Mountain's shared request/reply emitter; its channel argument is
			// not named like an `Emit*` call, so record those sites here.
			Emits.extend(
				super::Support::RequestEmits::Fn(&Text, &Relative, &Raw)
					.map_err(|Each| Enum::Manifest(Each))?,
			);

			Ok((
				Emits,
				::Derive::SkyChannel::Extract::Helper::Helpers::Fn(
					&Text, &Relative,
				)
				.map_err(|Each| Enum::Manifest(Each.join("; ")))?,
			))
		},
	)?;

	let SkyPaths = super::super::super::Walk::Fn::Fn(
		&LandRoot.join(super::Support::Constants::Sky::Const),
	);

	let SkyFound:Vec<Vec<Listen::Struct>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&SkyPaths,
			move |At:&PathBuf| -> Type<Vec<Listen::Struct>> {
				match At.extension().and_then(|Each| Each.to_str()) {
					Some("ts") | Some("tsx") => {},

					_ => return Ok(Vec::new()),
				}

				::Derive::SkyChannel::Extract::Listen::TypeScript::Fn(
					&super::super::super::Read::Fn(At)?,
					&super::super::super::Relative::Fn(LandRoot, At),
					&Spelled,
				)
				.map_err(|Each| Enum::Manifest(Each.join("; ")))
			},
		)?;

	let Emits:Vec<Emit::Struct> =
		MountainFound.iter().flat_map(|(Each, _)| Each.clone()).collect();

	let Helpers:Vec<
		::Derive::SkyChannel::Extract::Helper::Helper::Struct,
	> = MountainFound.into_iter().flat_map(|(_, Each)| Each).collect();

	let Emits = ::Derive::SkyChannel::Extract::Helper::Resolve::Fn(
		&Emits, &Helpers,
	);

	let Listens:Vec<Listen::Struct> = SkyFound.into_iter().flatten().collect();

	let Channels =
		::Derive::SkyChannel::Extract::Join::Fn(&Emits, &Listens);

	let Rendered = super::Support::Render::Fn(&Channels)?;

	Ok(super::Output::Struct {
		Plan:super::super::super::Artefact::Struct {
			Path:LandRoot.join(super::Support::Constants::Destination::Const),
			Text:Rendered,
		},

		Channels,
	})
}

use std::path::{Path, PathBuf};
use ::Derive::SkyChannel::Project::Emit;
use ::Derive::SkyChannel::Project::Listen;
use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
