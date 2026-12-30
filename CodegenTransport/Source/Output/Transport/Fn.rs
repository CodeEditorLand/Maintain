//! # CodegenTransport::Output::Transport::Fn: emit the generated Rust transport manifest and dispatch graphs
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `DeriveTransport::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, validate every entry's
//!   classified origin and project the compact `SkyEvent/` and
//!   `Swallow/<pattern>` rows through
//!   `DeriveTransport::Transport::Project::DispatchGraph::Fn`, render the Rust
//!   manifest and both compact dispatch files, and write
//!   each through `Generator::Codegen::Engine::Emit::Write` only when its bytes
//!   differ and `DryRun` is false; return whether any file changed. The
//!   manifest is emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` and the
//!   compact dispatch projection is emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs` and
//!   `Element/Wind/Source/Transport/Generated/DispatchGraph.ts`; the shared
//!   write stage gates the changed `.ts` output once at its real path.
//! - `MUST` refuse an unclassified dispatch route: the projection errors on an
//!   entry id outside the five classified families, so the build and the
//!   `Codegen Transport --Check` gate fail instead of emitting a row without an
//!   origin (mechanism: `Project::DispatchGraph::Fn`).
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `DeriveTransport::Transport::Fn` reads only the source tables).
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical derived-model
//!   or dispatch-row material, renderer identity and producer before rendering
//!   and parsing the generated Rust; a hit whose existing output still has its
//!   recorded SHA-256 skips rendering and writing, missed files render and
//!   parse concurrently on the bounded ordered pool, then write through the one
//!   write stage in declaration order and record their pre-render markers on a
//!   real run.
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
	let Model = ::DeriveTransport::Transport::Fn::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,
		&Model.Channels,
	)
	.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	let Model_Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
		"transport-model",
		std::slice::from_ref(&Model),
	);

	// One dispatch row per manifest entry: the typed dispatch graph is a
	// projection of the same derived model, so it cannot drift from the
	// transport manifest. An entry whose route family is unknown is refused
	// here and therefore fails the build and the `--Check` gate.
	let DispatchRows = ::DeriveTransport::Transport::Project::DispatchGraph::Fn(&Model)
		.map_err(|Why| Enum::Manifest(format!("dispatch-graph: {Why}")))?;

	let Dispatch_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"transport-dispatch",
			&DispatchRows,
		);

	let SurfaceRows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, LandRoot)
			.map_err(|Why| Enum::Manifest(format!("surface-descriptor: {Why}")))?;

	let SurfaceMeasured = Common::Surface::Measurement::Struct::Count(&SurfaceRows);

	let Surface_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"surface-descriptor",
			&SurfaceRows,
		);

	let SurfaceRustPath = LandRoot.join(
		"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
	);

	let SurfaceTsPath = LandRoot
		.join("Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts");

	let RustPath = LandRoot.join(super::Constants::RustTarget::Const);

	let DispatchRustPath = LandRoot.join(
		"Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs",
	);

	let DispatchTsPath = LandRoot
		.join("Element/Wind/Source/Transport/Generated/DispatchGraph.ts");

	let Changed = ::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: RustPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::Rust::RenderRust/1",
				Material: Model_Material,
				Render: Box::new(|| {
					let Rust = super::Rust::RenderRust::Fn(&Model);

					syn::parse_file(&Rust).map_err(|Why| {
						Enum::Manifest(format!(
							"transport: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(Rust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: DispatchRustPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::DispatchGraph::RenderRust/1",
				Material: Dispatch_Material.clone(),
				Render: Box::new(|| {
					let DispatchRust =
						::DeriveTransport::Transport::Project::DispatchGraph::RenderRust(
							&DispatchRows,
						);

					syn::parse_file(&DispatchRust).map_err(|Why| {
						Enum::Manifest(format!(
							"dispatch-graph: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(DispatchRust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: DispatchTsPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::DispatchGraph::RenderTs/1",
				Material: Dispatch_Material,
				Render: Box::new(|| {
					Ok(::DeriveTransport::Transport::Project::DispatchGraph::RenderTs(
						&DispatchRows,
					)
					.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: SurfaceRustPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::SurfaceDescriptor::RenderRust/1",
				Material: Surface_Material.clone(),
				Render: Box::new(|| {
					let SurfaceRust =
						::DeriveTransport::Transport::Project::SurfaceDescriptor::RenderRust(
							&SurfaceRows,
						);

					syn::parse_file(&SurfaceRust).map_err(|Why| {
						Enum::Manifest(format!(
							"surface-descriptor: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(SurfaceRust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: SurfaceTsPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::SurfaceDescriptor::RenderTs/1",
				Material: Surface_Material,
				Render: Box::new(|| {
					Ok(::DeriveTransport::Transport::Project::SurfaceDescriptor::RenderTs(
						&SurfaceRows,
					)
					.into_bytes())
				}),
			},
		],
	)?;

	if !DryRun {
		let Store_Path =
			LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Source_Digest = Hosted::Digest::Bytes::Fn(
			format!("{}:{}:{}", SurfaceRows.len(), SurfaceMeasured.Total, SurfaceMeasured.Weight)
				.as_bytes(),
		);

		let Derived =
			::DeriveTransport::Transport::Project::SurfaceDescriptor::Derived_Rows(
				&SurfaceRows,
				&SurfaceMeasured,
				&Source_Digest,
			);

		Store::Derived::Publish::Fn(&Store_Path, &Derived).map_err(|Why| {
			Enum::Manifest(format!("surface-descriptor: publish: {Why}"))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};