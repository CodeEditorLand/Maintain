//! # CodegenTransport::Output::Transport::Fn: emit the generated Rust transport manifest and SurfaceDescriptor projections
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `DeriveTransport::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, project the canonical
//!   canonical `Common::Notice::SurfaceDescriptor` (`Container<SurfaceKind>`)
//!   rows through
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn`
//!   (NoticeID + Body, including the SkyEvent, SwallowPolicy and DisablePolicy
//!   policy rows formerly owned by DispatchGraph), emit the universal Graph
//!   edges and type-shape catalog, and write each generated file through
//!   `Generator::Codegen::Engine::Emit::Write` only when its bytes differ and
//!   `DryRun` is false; return whether any file changed. The manifest is
//!   emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs`; the
//!   canonical SurfaceDescriptor projection is emitted as
//!   `Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs`
//!   and `Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts`; the
//!   retired DispatchGraph projections are no longer emitted.
//! - `MUST` refuse an unclassified route: `SurfaceDescriptor::Derive::Fn`
//!   errors on an entry id outside the five classified families, so the build
//!   and the `Codegen Transport --Check` gate fail instead of emitting a row
//!   without an origin.
//! - `MUST` gate the published derived Process rows: after the Process rows are
//!   published, `DeriveTransport::Transport::Project::Process::Published_Gate`
//!   reads them back from `Store::Derived::Process`, rebuilds the canonical
//!   process graph (`Common::Surface::Process::Graph_Of`/`Graph::Validate`) and
//!   refuses a missing, duplicate, disabled or uncovered process row; the
//!   per-process/per-schema Catalog measurement stays with `Summary`.
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `DeriveTransport::Transport::Fn` reads only the source
//!   tables).
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   derived-model or dispatch-row material, renderer identity and producer
//!   before rendering and parsing the generated Rust; a hit whose existing
//!   output still has its recorded SHA-256 skips rendering and writing, missed
//!   files render and parse concurrently on the bounded ordered pool, then
//!   write through the one write stage in declaration order and record their
//!   pre-render markers on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Emits the universal Graph edges from the same descriptor rows through
//!   `DeriveTransport::Transport::Project::SurfaceGraph`: typed canonical
//!   `Common::Notice::Link<R>`/`Edge<R>` accessors, consumer OwnerGate/Router/
//!   Codec/EffectLedger lookups, and `Store::Derived::SurfaceDescriptor`
//!   `RowKind = Edge` / `GraphSummary` rows. `SurfaceGraph::Validate` builds
//!   the closure graph through `Common::Surface::Gap::Graph::Build`/`Evaluate`
//!   and refuses a missing, extra, duplicate or unknown edge before any write.
//! - A real run publishes the canonical `Common::Notice::TypeDescriptor` rows
//!   through `Store::Derived::Ontology::Publish` (kind `TypeDescriptor`)
//!   alongside the SurfaceDescriptor and Process rows; the publication
//!   validates the descriptor, registry and graph laws on the persisted rows,
//!   and `Store::Knowledge::Carrier::Project` projects them into
//!   Container/facet rows.
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not switch a runtime dispatcher to the generated rows; the manifest
//!   and SurfaceDescriptor rows are declaration tables and the adapters consume
//!   them later.
//! - Does not verify that a row's handler executes or that a wire is mounted;
//!   the coverage tests check the source-to-manifest relation.

/// Emit the generated Rust transport manifest and SurfaceDescriptor
/// projections.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, validated or
/// rendered, or when a target cannot be compared or written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Model = ::DeriveTransport::Transport::Fn::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,
		&Model.Channels,
	)
	.map_err(|Why| RuntimeErrorEnum::Manifest(format!("transport: {Why}")))?;

	let Model_Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
		"transport-model",
		std::slice::from_ref(&Model),
	);

	::DeriveTransport::Transport::Project::SurfaceRows::Ensure(LandRoot)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!("surface-rows: {Why}"))
		})?;

	let SurfaceRows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, LandRoot,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!("surface-descriptor: {Why}"))
		})?;

	let SurfaceBodies: Vec<Common::Surface::Descriptor::Struct> =
		SurfaceRows.iter().map(|Row| Row.Body.clone()).collect();

	let SurfaceMeasured =
		Common::Surface::Measurement::Struct::Count(&SurfaceBodies);

	let SurfaceGraphEdges =
		::DeriveTransport::Transport::Project::SurfaceGraph::Edges(
			&SurfaceRows,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!("surface-graph: {Why}"))
		})?;

	::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
		&SurfaceRows,
		&SurfaceGraphEdges,
	)
	.map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!("surface-graph: {Why}"))
	})?;

	let Surface_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"surface-descriptor",
			&SurfaceRows,
		);

	let TypeShape_Catalog =
		::DeriveTransport::Transport::Project::TypeShape::Fn(LandRoot)
			.map_err(|Why| {
				RuntimeErrorEnum::Manifest(format!("type-shape-catalog: {Why}"))
			})?;

	let TypeShape_Rows: Vec<Common::Notice::TypeDescriptor> =
		TypeShape_Catalog.Descriptors().into_iter().cloned().collect();

	let TypeShape_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"type-descriptor-catalog",
			&TypeShape_Rows,
		);

	let Process_Rows = ::DeriveTransport::Transport::Project::Process::Fn(
		LandRoot,
	)
	.map_err(|Why| RuntimeErrorEnum::Manifest(format!("process: {Why}")))?;

	let Process_Bodies: Vec<Common::Surface::Process::Row> =
		Process_Rows.iter().map(|Row| Row.Body.clone()).collect();

	Common::Surface::Process::Coverage_Gate(
		&Process_Bodies,
		&["MainThreadProtocol", "SurfaceDescriptor", "ExtensionAPI"],
	)
	.map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!("process-coverage: {Why}"))
	})?;

	let Process_Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
			"process",
			&Process_Rows,
		);

	let ProcessRustPath = LandRoot
		.join("Element/Mountain/Configuration/Generated/Transport/Process.rs");

	let ProcessTsPath =
		LandRoot.join("Element/Wind/Source/Transport/Generated/Process.ts");

	let SurfaceRustPath = LandRoot.join(
		"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
	);

	let SurfaceTsPath = LandRoot
		.join("Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts");

	let RustPath = LandRoot.join(super::Constants::RustTarget::Const);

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
						RuntimeErrorEnum::Manifest(format!(
							"transport: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(Rust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: SurfaceRustPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::SurfaceDescriptor::RenderRust/1",
				Material: Surface_Material.clone(),
				Render: Box::new(|| {
					let SurfaceRust =
						::DeriveTransport::Transport::Project::SurfaceDescriptor::Render::Rust::Fn(
							&SurfaceRows,
						)
						.map_err(|Why| RuntimeErrorEnum::Manifest(format!("surface-descriptor: {Why}")))?;

					syn::parse_file(&SurfaceRust).map_err(|Why| {
						RuntimeErrorEnum::Manifest(format!(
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
					let SurfaceTs =
						::DeriveTransport::Transport::Project::SurfaceDescriptor::Render::TypeScript::Fn(
							&SurfaceRows,
						)
						.map_err(|Why| RuntimeErrorEnum::Manifest(format!("surface-descriptor: {Why}")))?;

					Ok(SurfaceTs.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs",
				),
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::TypeDescriptor::RenderRust/1",
				Material: TypeShape_Material.clone(),
				Render: Box::new(|| {
					let TypeShapeRust = ::DeriveTransport::Transport::Project::TypeShape::Render_Rust(LandRoot)
						.map_err(|Why| RuntimeErrorEnum::Manifest(format!("type-shape-catalog: {Why}")))?;

					syn::parse_file(&TypeShapeRust).map_err(|Why| {
						RuntimeErrorEnum::Manifest(format!(
							"type-shape-catalog: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(TypeShapeRust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: ProcessRustPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::Process::RenderRust/1",
				Material: Process_Material.clone(),
				Render: Box::new(|| {
					let ProcessRust = ::DeriveTransport::Transport::Project::Process::RenderRust(&Process_Rows);

					syn::parse_file(&ProcessRust).map_err(|Why| {
						RuntimeErrorEnum::Manifest(format!(
							"process: generated Rust does not parse: {Why}"
						))
					})?;

					Ok(ProcessRust.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: ProcessTsPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Output::Transport::Process::RenderTs/1",
				Material: Process_Material,
				Render: Box::new(|| {
					Ok(::DeriveTransport::Transport::Project::Process::RenderTs(&Process_Rows).into_bytes())
				}),
			},
		],
	)?;

	if !DryRun {
		let Store_Path =
			LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Source_Digest = Hosted::Digest::Bytes::Fn(
			format!(
				"{}:{}:{}:{}",
				SurfaceRows.len(),
				SurfaceMeasured.Total,
				SurfaceMeasured.Weight,
				SurfaceGraphEdges.len()
			)
			.as_bytes(),
		);

		let Derived =
			::DeriveTransport::Transport::Project::SurfaceDescriptor::Store::DerivedRows::Fn(
				&SurfaceRows,

				&SurfaceMeasured,

				&Source_Digest,
			)
			.map_err(|Why| RuntimeErrorEnum::Manifest(format!("surface-descriptor: {Why}")))?;

		Store::Derived::Publish::Fn(&Store_Path, &Derived).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"surface-descriptor: publish: {Why}"
			))
		})?;

		let Process_Digest = Hosted::Digest::Bytes::Fn(
			format!("process:{}", Process_Rows.len()).as_bytes(),
		);

		let Process_Derived =
			::DeriveTransport::Transport::Project::Process::Derived_Rows(
				&Process_Rows,
				&Process_Digest,
			);

		Store::Derived::Publish::Fn(&Store_Path, &Process_Derived).map_err(
			|Why| {
				RuntimeErrorEnum::Manifest(format!("process: publish: {Why}"))
			},
		)?;

		::DeriveTransport::Transport::Project::Process::Published_Gate(
			LandRoot,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!("process-coverage: {Why}"))
		})?;

		let TypeDescriptor_Digest = Hosted::Digest::Bytes::Fn(
			format!("type-descriptor-catalog:{}", TypeShape_Catalog.Len())
				.as_bytes(),
		);

		Store::Derived::Ontology::Publish(
			&Store_Path,
			&TypeShape_Catalog,
			&TypeDescriptor_Digest,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"type-descriptor: publish: {Why}"
			))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
