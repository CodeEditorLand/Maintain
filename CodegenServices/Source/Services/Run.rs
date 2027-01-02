//! # CodegenServices::Services::Run: emit the Sky bridge Services declarations and the typed service registry
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: load the typed manifest
//!   and facts, validate the manifest against the fact rows, render, write
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`, the compact typed
//!   TypeScript keys/reader registry
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts`, the lazy
//!   typed service row table
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.Table.ts` and the typed
//!   Rust registry
//!   `Element/Common/Configuration/Source/Generated/ServiceRegistry.rs` through
//!   `Generator::Codegen::Engine::Emit::Write` only when their bytes differ and
//!   `DryRun` is false, and return whether any changed; the shared write stage
//!   gates each changed `.ts` output once at its real path.
//! - `MUST` project every registry row from the same manifest bag keys that
//!   `Check::Validate::Fn` resolves against the Rest facts (mechanism:
//!   `Registry::Rows::Fn`).
//! - Each artifact probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical manifest-row
//!   material, renderer identity and producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering and
//!   writing, missed artifacts render concurrently on the bounded ordered pool,
//!   then write through the one write stage in declaration order and record
//!   their pre-render markers on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unresolved fact, an absent fact member or a write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not extract new fact rows from upstream; the typed manifest names the
//!   rows Rest already generated.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.

/// Emit the Sky bridge Services declarations from the typed manifest and
/// the Rest fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the manifest or facts cannot be read, the
/// manifest does not validate, the shared write stage refuses the generated
/// TypeScript, or the target cannot be compared or written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Manifest = super::Record::Manifest::Fn::Fn();

	let (Services, Schemas) = super::Facts::Fn(LandRoot)?;

	super::Check::Validate::Fn(&Manifest, &Services, &Schemas)
		.map_err(RuntimeErrorEnum::Manifest)?;

	let RegistryRows = super::Registry::Rows::Fn(&Manifest)
		.map_err(RuntimeErrorEnum::Manifest)?;

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
		"services-manifest",
		std::slice::from_ref(&Manifest),
	);

	::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: TargetPath,
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Services::Render/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Render::Fn(&Manifest)?.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::RegistryTypeScript::Const),
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Services::Registry::RenderTypeScript/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Registry::RenderTypeScript::Fn(&RegistryRows)
						.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::RegistryTable::Const),
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Services::Registry::RenderTypeScriptTable/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Registry::RenderTypeScript::Table(&RegistryRows)
						.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::RegistryRust::Const),
				Producer: super::Constants::Producer::Const,
				Renderer: "Codegen::Generator::Services::Registry::RenderRust/1",
				Material,
				Render: Box::new(|| {
					Ok(super::Registry::RenderRust::Fn(&RegistryRows)
						.into_bytes())
				}),
			},
		],
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
