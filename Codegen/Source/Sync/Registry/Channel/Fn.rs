//! # Codegen::Sync::Registry::Channel::Fn: render the channel registry mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: render the
//!   `DefineChannels!` table through `Codegen::Sync::Mirror`
//!   (`Generator::Codegen::Engine::Table::Render`: the rows are a
//!   `Model::Value::Enum::Object_Spaced` patched into the `default` table at
//!   its OXC span) with the channel destination, aliases and `satisfies` type.
//! - `MUST` read the alias pairs from the declared alias table through
//!   `Derive::Channel::Extract::Aliases::Fn`, never from a local copy
//!   (mechanism: the one `Extract::Aliases::Fn` call).
//! - `MUST` derive the rows from `Derive::Channel::Extract::Fn::Fn` with the
//!   `DefineChannels` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Fn::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not verify the Common `RustAndTypeScriptTablesAgree` test's mirror;
//!   the test remains the cross-check.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the channel registry mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, the alias table is missing, or the rendered TypeScript does not
/// parse.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {
	let AliasesText = super::super::super::Read::Fn(
		&LandRoot.join(super::Constants::Aliases::Const),
	)?;

	let Pairs = ::Derive::Channel::Extract::Aliases::Fn(
		&AliasesText,
		super::Constants::Aliases::Const,
		"Const",
	)
	.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	let Aliases:Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	super::super::super::Mirror::Fn::Fn(
		LandRoot,
		super::super::super::Mirror::Request::Struct {
			Aliases:&Aliases,

			Destination:super::Constants::Destination::Const,

			Kind:"channel",

			Macro:super::Constants::Macro::Const,

			Source:super::Constants::Source::Const,

			Tag:"Channel",

			Tail:"Readonly<Record<string, string>>",
		},
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
