//! # Codegen::Output::Transport::Fn: emit the generated Rust and TypeScript transport manifests
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `Derive::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, project every entry
//!   through `Derive::Transport::Project::DispatchGraph::Fn` into one typed
//!   dispatch row, render and validate the manifest and dispatch files, and
//!   write each through `Codegen::Engine::Emit::Write` only when its bytes
//!   differ and `DryRun` is false; return whether any file changed. The
//!   dispatch graph is emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs` and
//!   `Element/Wind/Source/Transport/Generated/DispatchGraph.ts`.
//! - `MUST` refuse an unclassified dispatch route: the projection errors on an
//!   entry id outside the five classified families, so the build and the
//!   `Codegen Transport --Check` gate fail instead of emitting a row without an
//!   origin (mechanism: `Project::DispatchGraph::Fn`).
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `Derive::Transport::Fn` reads only the source tables).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not switch a runtime dispatcher to the generated rows; the manifest
//!   and dispatch graph are declaration tables and the adapters consume them
//!   later.
//! - Does not verify that a row's handler executes or that a wire is mounted;
//!   the coverage tests check the source-to-manifest relation.

/// Emit the generated Rust and TypeScript transport manifests.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, validated or
/// rendered, or when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let Model = crate::Derive::Transport::Fn::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,

		&Model.Channels,
	)
	.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	let Rust = super::Rust::RenderRust::Fn(&Model);

	syn::parse_file(&Rust).map_err(|Why| {
		Enum::Manifest(format!(
			"transport: generated Rust does not parse: {Why}"
		))
	})?;

	let Ts = super::TypeScript::RenderTs::Fn(&Model)?;

	// One dispatch row per manifest entry: the typed dispatch graph is a
	// projection of the same derived model, so it cannot drift from the
	// transport manifest. An entry whose route family is unknown is refused
	// here and therefore fails the build and the `--Check` gate.
	let DispatchRows =
		crate::Derive::Transport::Project::DispatchGraph::Fn(&Model)
			.map_err(|Why| Enum::Manifest(format!("dispatch-graph: {Why}")))?;

	let DispatchRust =
		crate::Derive::Transport::Project::DispatchGraph::RenderRust(
			&DispatchRows,
		);

	syn::parse_file(&DispatchRust).map_err(|Why| {
		Enum::Manifest(format!(
			"dispatch-graph: generated Rust does not parse: {Why}"
		))
	})?;

	let DispatchTs = crate::Derive::Transport::Project::DispatchGraph::RenderTs(
		&DispatchRows,
	);

	let DispatchTs = crate::Codegen::Engine::Table::Validate::Fn(
		"DispatchGraph",

		&DispatchTs,
	)?;

	let RustPath = LandRoot.join(super::Constants::RustTarget::Const);

	let TsPath = LandRoot.join(super::Constants::TsTarget::Const);

	let DispatchRustPath = LandRoot.join(
		"Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs",
	);

	let DispatchTsPath = LandRoot
		.join("Element/Wind/Source/Transport/Generated/DispatchGraph.ts");

	let RustEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&RustPath,

		&Rust,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	let TsEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&TsPath,

		&Ts,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	let DispatchRustEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&DispatchRustPath,

		&DispatchRust,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	let DispatchTsEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&DispatchTsPath,

		&DispatchTs,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	Ok(RustEmit.Changed
		|| TsEmit.Changed
		|| DispatchRustEmit.Changed
		|| DispatchTsEmit.Changed)
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
