//! # CodegenSync::Sync::Registry::Channel::Fn: render the channel registry mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Output::ChannelOutputRow>`: render the
//!   `DefineChannels!` table once through `Mirror::Pairs::Fn` and emit three
//!   files: the main `Channel.ts` barrel, the compact `Channel.Constants.ts`
//!   startup projection (`ChannelRoutePrefixes` plus the declared `Startup`
//!   variants resolved from the same rows) and the lazy `Channel.Table.ts` full
//!   row table rendered through `Mirror::Render::Fn` with the channel
//!   `satisfies` type.
//! - `MUST` read the alias pairs from the declared alias table through
//!   `DeriveChannel::Channel::Extract::Aliases::Fn`, never from a local copy
//!   (mechanism: the one `Extract::Aliases::Fn` call).
//! - `MUST` derive the rows from `DeriveChannel::Channel::Extract::Fn::Fn` with
//!   the `DefineChannels` macro, never from a regex over the file text
//!   (mechanism: the one `Mirror::Pairs::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST` refuse a declared startup variant absent from the derived table or
//!   listed twice, naming the variant (mechanism: the `Startup` lookup).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Output::ChannelOutputRow` holding the three
//!   `Artefact`s).
//!
//! ## Limits
//!
//! - The Common source-text mirror tests were pruned: this generator plus the
//!   generated-output freshness gate enforce the mirror from the one table.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the channel barrel, compact startup projection and lazy row table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, the alias table is missing, a declared startup variant is absent
/// or duplicated, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<super::Output::ChannelOutputRow> {
	let AliasesText = super::super::super::Read::Fn(
		&LandRoot.join(super::Constants::Aliases::Const),
	)?;

	let Pairs = ::DeriveChannel::Channel::Extract::Aliases::Fn(
		&AliasesText,
		super::Constants::Aliases::Const,
		"Const",
	)
	.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))?;

	let Aliases: Vec<(&str, &str)> = Pairs
		.iter()
		.map(|(Rust, TypeScript)| (Rust.as_str(), TypeScript.as_str()))
		.collect();

	let Pairs = super::super::super::Mirror::Pairs::Fn(
		LandRoot,
		::DeriveChannel::SkyEvent::Constants::Source::Const,
		::DeriveChannel::SkyEvent::Constants::Macro::Const,
		"channel",
		&Aliases,
	)?;

	let mut StartupPairs: Vec<(String, String)> = Vec::new();

	for &Variant in super::Constants::Startup::Const {
		let TypeScriptName =
			::DeriveChannel::Channel::Project::Name::Fn(Variant, &Aliases);

		if StartupPairs.iter().any(|(Name, _)| Name == &TypeScriptName) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"Channel: startup variant `{Variant}` is listed twice"
			)));
		}

		let Wire = Pairs
			.iter()
			.find(|(Name, _)| Name == &TypeScriptName)
			.map(|(_, Wire)| Wire.clone())
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"Channel: startup variant `{Variant}` is not in the channel table"
				))
			})?;

		StartupPairs.push((TypeScriptName, Wire));
	}

	let TableText = super::super::super::Mirror::Render::Fn(
		::DeriveChannel::SkyEvent::Constants::Source::Const,
		&Pairs,
		"Readonly<Record<string, string>>",
		"Channel",
	)?;

	let CompactText = super::Render::Compact(
		::DeriveChannel::SkyEvent::Constants::Source::Const,
		&Pairs,
		&StartupPairs,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	let MainText = super::Render::Main(
		::DeriveChannel::SkyEvent::Constants::Source::Const,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	Ok(super::Output::ChannelOutputRow {
		Main: super::super::super::Artefact::SyncArtefact {
			Path: LandRoot.join(super::Constants::Destination::Const),

			Text: MainText,
		},

		Compact: super::super::super::Artefact::SyncArtefact {
			Path: LandRoot.join(super::Constants::Compact::Const),

			Text: CompactText,
		},

		Table: super::super::super::Artefact::SyncArtefact {
			Path: LandRoot.join(super::Constants::Table::Const),

			Text: TableText,
		},
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
