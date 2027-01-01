//! # CodegenSync::Sync::Registry::SkyEvent::Fn: render the Sky event registry mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: render the
//!   `DefineSkyEvents!` table through `CodegenSync::Sync::Mirror`
//!   (`Generator::Codegen::Engine::Table::Render`: the rows are a
//!   `Model::Value::Enum::Object_Spaced` patched into the `default` table at
//!   its OXC span) with the Sky event destination, aliases and `satisfies`
//!   type.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   through `DeriveChannel::Channel::Extract::Aliases::Fn`, never from a local
//!   copy (mechanism: the one `Extract::Aliases::Fn` call in
//!   `CommonAliases::Fn`).
//! - `MUST` derive the rows from `DeriveChannel::Channel::Extract::Fn::Fn` with
//!   the `DefineSkyEvents` macro, never from a regex over the file text
//!   (mechanism: the one `Mirror::Rows::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The Common source-text mirror tests were pruned: this generator plus the
//!   generated-output freshness gate enforce the mirror from the one table.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the Sky event registry mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, the alias table is missing, or the rendered TypeScript does not
/// parse.
pub fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<super::super::super::Artefact::SyncArtefact> {
	let Pairs = ::DeriveChannel::SkyEvent::CommonAliases::Fn(LandRoot)?;

	let Aliases: Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	super::super::super::Mirror::Fn::Fn(
		LandRoot,
		super::super::super::Mirror::Request::MirrorRequestRow {
			Aliases: &Aliases,

			Destination: super::Constants::Destination::Const,

			Kind: "Sky event",

			Macro: DeriveChannel::SkyEvent::Constants::Macro::Const,

			Source: DeriveChannel::SkyEvent::Constants::Source::Const,

			Tag: "SkyEvent",

			Tail: "Readonly<Record<string, `sky://${string}`>>",
		},
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
