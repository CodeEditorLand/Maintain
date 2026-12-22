//! # Codegen::Sync::SkyEvent: the Sky event mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: render the `DefineSkyEvents!`
//!   table through `Codegen::Sync::Mirror` with the Sky event destination,
//!   aliases and `satisfies` type.
//! - `Raw(LandRoot:&Path) -> Type<Vec<Event::Struct>>`: the same table with the
//!   Rust variant spelling, for consumers that resolve a
//!   `SkyEvent::Enum::<Variant>` path in Rust source.
//! - `Spelled(LandRoot:&Path) -> Type<Vec<Event::Struct>>`: the same table with
//!   the TypeScript property spelling, for consumers that match a
//!   `SkyEvent.<Variant>` reference in TypeScript source.
//! - `MUST` derive the rows from `Derive::Channel::Extract::Fn` with the
//!   `DefineSkyEvents` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Rows::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not verify the Common `RustAndTypeScriptTablesAgree` test's alias
//!   list; the test remains the cross-check.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the mirror and the listener scan read one derived table, so the
//! alias spelling has a single owner.

use std::path::Path;

use crate::{Derive::Channel::Project::Event, Runtime::Error::Result::Type};

/// The single source of truth for the Sky event registry.
const Source:&str = "Element/Common/Configuration/Source/IPC/SkyEvent.rs";

/// The generated TypeScript mirror of the Sky event registry.
const Destination:&str = "Element/Wind/Source/IPC/SkyEvent.ts";

/// The macro that declares the variant-to-wire table.
const Macro:&str = "DefineSkyEvents";

/// The one Sky event whose TypeScript spelling differs from its Rust variant
/// while binding the same wire (`SkyEvent.rs`'s own test declares it).
const Aliases:&[(&str, &str)] = &[("TerminalProcessID", "TerminalProcessId")];

/// Render the Sky event registry mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {

	super::Mirror::Fn::Fn(
		LandRoot,

		super::Mirror::Request {
			Aliases,

			Destination,

			Kind:"Sky event",

			Macro,

			Source,

			Tag:"SkyEvent",

			Tail:"Readonly<Record<string, `sky://${string}`>>",
		},
	)
}

/// The event table with the Rust variant spelling.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Raw(LandRoot:&Path) -> Type<Vec<Event::Struct>> {

	super::Mirror::Rows::Fn(LandRoot, Source, Macro, "Sky event")
}

/// The event table with the TypeScript property spelling.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Spelled(LandRoot:&Path) -> Type<Vec<Event::Struct>> {

	let Events = super::Mirror::Rows::Fn(LandRoot, Source, Macro, "Sky event")?;

	Ok(Events
		.into_iter()
		.map(|Each| {
			Event::Struct {
				Variant:super::Mirror::Name::Fn(&Each.Variant, Aliases),

				Wire:Each.Wire,
			}
		})
		.collect())
}
