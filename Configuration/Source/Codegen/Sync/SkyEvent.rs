//! # Codegen::Sync::SkyEvent: the Sky event mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: render the `DefineSkyEvents!`
//!   table through `Codegen::Sync::Mirror` (TSrc `Codegen::Table::Render`: the
//!   rows are a `Model::Value::Object_Spaced` patched into the `default` table
//!   at its OXC span) with the Sky event destination, aliases and `satisfies`
//!   type.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   through `Derive::Channel::Extract::Aliases`, never from a local copy
//!   (mechanism: the one `Extract::Aliases` call in `CommonAliases`).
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
//! - Does not verify the Common `RustAndTypeScriptTablesAgree` test's mirror;
//!   the test remains the cross-check.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the mirror and the listener scan read one derived table, so the
//! alias spelling has a single owner.

use std::path::Path;

use crate::{
	Derive::Channel::Project::Event,
	Runtime::Error::{Enum, Result::Type},
};

/// The single source of truth for the Sky event registry.
const Source:&str = "Element/Common/Configuration/Source/IPC/SkyEvent.rs";

/// The generated TypeScript mirror of the Sky event registry.
const Destination:&str = "Element/Wind/Source/IPC/SkyEvent.ts";

/// The macro that declares the variant-to-wire table.
const Macro:&str = "DefineSkyEvents";

/// Render the Sky event registry mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, the alias table is missing, or the rendered TypeScript does not
/// parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let Pairs = CommonAliases(LandRoot)?;

	let Aliases:Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	super::Mirror::Fn::Fn(
		LandRoot,
		super::Mirror::Request {
			Aliases:&Aliases,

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
	let Pairs = CommonAliases(LandRoot)?;

	let Aliases:Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	let Events = super::Mirror::Rows::Fn(LandRoot, Source, Macro, "Sky event")?;

	Ok(Events
		.into_iter()
		.map(|Each| {
			Event::Struct {
				Variant:super::Mirror::Name::Fn(&Each.Variant, &Aliases),

				Wire:Each.Wire,
			}
		})
		.collect())
}

/// Read the Common `const Aliases` pairs for the Sky event mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or has no
/// `Aliases` table.
fn CommonAliases(LandRoot:&Path) -> Type<Vec<(String, String)>> {
	let Text = super::Read::Fn(&LandRoot.join(Source))?;

	crate::Derive::Channel::Extract::Aliases(&Text, Source)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))
}
