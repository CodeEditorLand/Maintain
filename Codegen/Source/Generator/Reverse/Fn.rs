//! # Codegen::Generator::Reverse::Fn: emit the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows and the
//!   ExtHost protocol projection through `Derive::Reverse::Fn::Derive`, render
//!   every output, write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts`,
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts` and
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts` through
//!   `Codegen::Engine::Emit::Write`, and write the `RouteFacts` section of
//!   `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` only when
//!   their bytes differ and `DryRun` is false; the shared write stage gates
//!   each changed emitted `.ts` output once at its real path.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `Derive::Reverse::Fn::Derive` ignores the generated section).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the policy write follows the `if DryRun` early return).
//! - `MUST` validate the generated policy TypeScript only when the rendered
//!   policy differs from the authored file, so an unchanged policy is not
//!   parsed or type-checked (mechanism: the `PolicyChanged` match). The policy
//!   is written directly, so this `Table::Validate` call is its one tsrs gate.
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - Does not switch the runtime dispatcher to the generated rows; Phase 1a
//!   keeps `Protocol/Reverse.ts` authoritative for handler behaviour and the
//!   parity test proves the derived metadata still equals it.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - `ReversePolicy.ts` is authored except for the generated `RouteFacts`
//!   section, so that one section is compared and written directly; the shared
//!   write stage would stamp a second provenance banner and reformat the
//!   authored sections.

/// Emit the generated reverse route manifest and fact section.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, rendered or
/// validated, or the route cannot be written, and `Enum::IO` when the authored
/// policy cannot be written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Derived = ::Derive::Reverse::Fn::Derive(LandRoot)?;

	let Rows = &Derived.Rows;

	let Text = super::Render::Fn(Rows)?;

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let PolicyPath = LandRoot.join(super::Constants::PolicyTarget::Const);

	let Current = std::fs::read_to_string(&PolicyPath).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyPath.display()
		))
	})?;

	let PolicyText = super::RenderPolicy::Fn(Rows, &Current)?;

	let PolicyChanged = PolicyText != Current;

	let PolicyText = match PolicyChanged {
		true => ::Generator::Codegen::Engine::Table::Validate::Fn(
			"ReversePolicy",
			&PolicyText,
		)?,

		false => PolicyText,
	};

	let AdaptersText = super::RenderAdapters::Fn(Rows)?;

	let AdaptersPath = LandRoot.join(super::Constants::AdaptersTarget::Const);

	let ProtocolText = super::RenderProtocol::Fn(&Derived.Protocol)?;

	let ProtocolPath = LandRoot.join(super::Constants::ProtocolTarget::Const);

	let RouteEmit = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&TargetPath,
		Text.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let RouteChanged = RouteEmit.Changed;

	let AdaptersEmit = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&AdaptersPath,
		AdaptersText.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let AdaptersChanged = AdaptersEmit.Changed;

	let ProtocolEmit = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&ProtocolPath,
		ProtocolText.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let ProtocolChanged = ProtocolEmit.Changed;

	if DryRun {
		return Ok(RouteChanged
			|| PolicyChanged
			|| AdaptersChanged
			|| ProtocolChanged);
	}

	if PolicyChanged {
		std::fs::write(&PolicyPath, &PolicyText).map_err(Enum::IO)?;
	}

	Ok(RouteChanged || PolicyChanged || AdaptersChanged || ProtocolChanged)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
