//! # Codegen::Sync::Channel: the channel mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: render the `DefineChannels!` table
//!   through `Codegen::Sync::Mirror` with the channel destination, aliases and
//!   `satisfies` type.
//! - `MUST` derive the rows from `Derive::Channel::Extract::Fn` with the
//!   `DefineChannels` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Fn::Fn` call).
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
//! Because: the mirror is a projection of one derived table, so a build can
//! render it without a human running a generator.

use std::path::Path;

use crate::Runtime::Error::Result::Type;

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
const Source:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// The generated TypeScript mirror of the channel registry.
const Destination:&str = "Element/Wind/Source/IPC/Channel.ts";

/// The macro that declares the variant-to-wire table.
const Macro:&str = "DefineChannels";

/// The one channel whose TypeScript property spelling differs from its Rust
/// variant while binding the same wire (`Channel.rs`'s own test declares it).
const Aliases:&[(&str, &str)] =
	&[("LanguagesGetEncodedLanguageID", "LanguagesGetEncodedLanguageId")];

/// Render the channel registry mirror.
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

			Kind:"channel",

			Macro,

			Source,

			Tag:"Channel",

			Tail:"Readonly<Record<string, string>>",
		},
	)
}
