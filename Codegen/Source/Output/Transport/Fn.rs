//! # Codegen::Output::Transport::Fn: emit the generated Rust transport manifest and dispatch graphs
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `Derive::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, project every entry
//!   through `Derive::Transport::Project::DispatchGraph::Fn` into one typed
//!   dispatch row, render the Rust manifest and both dispatch files, and write
//!   each through `Generator::Codegen::Engine::Emit::Write` only when its bytes differ and
//!   `DryRun` is false; return whether any file changed. The manifest is
//!   emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` and the
//!   dispatch graph is emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs` and
//!   `Element/Wind/Source/Transport/Generated/DispatchGraph.ts`; the shared
//!   write stage gates the changed `.ts` output once at its real path.
//! - `MUST` refuse an unclassified dispatch route: the projection errors on an
//!   entry id outside the five classified families, so the build and the
//!   `Codegen Transport --Check` gate fail instead of emitting a row without an
//!   origin (mechanism: `Project::DispatchGraph::Fn`).
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `Derive::Transport::Fn` reads only the source tables).
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Fn` with the canonical derived-model or dispatch-row material,
//!   renderer identity and producer before rendering and parsing the generated
//!   Rust; a hit whose existing output still has its recorded SHA-256 skips
//!   rendering and writing, and a miss renders, parses, writes through the one
//!   write stage and records the pre-render marker on a real run.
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

/// Emit the generated Rust transport manifest and dispatch graphs.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, validated or
/// rendered, or when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Model = ::Derive::Transport::Fn::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,
		&Model.Channels,
	)
	.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	let Model_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"transport-model",
			std::slice::from_ref(&Model),
		);

	// One dispatch row per manifest entry: the typed dispatch graph is a
	// projection of the same derived model, so it cannot drift from the
	// transport manifest. An entry whose route family is unknown is refused
	// here and therefore fails the build and the `--Check` gate.
	let DispatchRows =
		::Derive::Transport::Project::DispatchGraph::Fn(&Model)
			.map_err(|Why| Enum::Manifest(format!("dispatch-graph: {Why}")))?;

	let Dispatch_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"transport-dispatch",
			&DispatchRows,
	);

	let RustPath = LandRoot.join(super::Constants::RustTarget::Const);

	let DispatchRustPath = LandRoot.join(
		"Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs",
	);

	let DispatchTsPath = LandRoot
		.join("Element/Wind/Source/Transport/Generated/DispatchGraph.ts");

	let RustEmit = ::Generator::Codegen::Engine::Emit::Skip::Fn(
		LandRoot,
		&RustPath,
		super::Constants::Producer::Const,
		"Codegen::Output::Transport::Rust::RenderRust/1",
		&Model_Material,
		DryRun,
		|| {
			let Rust = super::Rust::RenderRust::Fn(&Model);

			syn::parse_file(&Rust).map_err(|Why| {
				Enum::Manifest(format!(
					"transport: generated Rust does not parse: {Why}"
				))
			})?;

			Ok(Rust.into_bytes())
		},
	)?;

	let DispatchRustEmit = ::Generator::Codegen::Engine::Emit::Skip::Fn(
		LandRoot,
		&DispatchRustPath,
		super::Constants::Producer::Const,
		"Codegen::Output::Transport::DispatchGraph::RenderRust/1",
		&Dispatch_Material,
		DryRun,
		|| {
			let DispatchRust =
				::Derive::Transport::Project::DispatchGraph::RenderRust(
					&DispatchRows,
				);

			syn::parse_file(&DispatchRust).map_err(|Why| {
				Enum::Manifest(format!(
					"dispatch-graph: generated Rust does not parse: {Why}"
				))
			})?;

			Ok(DispatchRust.into_bytes())
		},
	)?;

	let DispatchTsEmit = ::Generator::Codegen::Engine::Emit::Skip::Fn(
		LandRoot,
		&DispatchTsPath,
		super::Constants::Producer::Const,
		"Codegen::Output::Transport::DispatchGraph::RenderTs/1",
		&Dispatch_Material,
		DryRun,
		|| {
			Ok(
				::Derive::Transport::Project::DispatchGraph::RenderTs(
					&DispatchRows,
				)
				.into_bytes(),
			)
		},
	)?;

	Ok(RustEmit.Changed || DispatchRustEmit.Changed || DispatchTsEmit.Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
