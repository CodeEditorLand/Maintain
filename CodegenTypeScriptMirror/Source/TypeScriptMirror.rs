//! # CodegenTypeScriptMirror::TypeScriptMirror: emit the Common Interface Container/Ontology TS mirrors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: project every module in
//!   `Carrier::Mirror::Modules::All()` (the Interface/Container.ts +
//!   Container/*.ts barrel and leaves, and Interface/Ontology.ts +
//!   Ontology/*.ts barrel and leaves) to its stable checked-in path in place,
//!   write each only when its bytes differ and `DryRun` is false, and return
//!   whether any file changed.
//! - `Render_Module(Module) -> Result<String, String>`: compose the authored
//!   module header, typed imports and typed declarations through
//!   `Syntactic::TypeScript::Emit::Module::Fn`; the shared write stage stamps
//!   the provenance banner from the Producer and no hand-assembled TypeScript
//!   text is built here.
//! - Each artifact probes the shared `Hosted::Stage::Cache` through
//!   `CodegenOutput::Output::Batch::Bytes`/`Emit::Skip::Begin` with the
//!   mirror owner material, renderer identity and producer before rendering; a
//!   hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, missed outputs render on the bounded ordered pool, then write
//!   through the one write stage in module order and record their pre-render
//!   markers on a real run.
//! - Refuses a render or write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Renders only authored mirror rows; interface/type shapes live in
//!   `Carrier::Mirror`, closed labels/maps read the Carrier owner enums and
//!   functions at generation time.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` at its real path.

/// Emit the Common Interface Container/Ontology TypeScript mirrors in place.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Producer = "Maintain Codegen TypeScriptMirror";

	let mut Jobs: Vec<::CodegenOutput::Output::Batch::Job<'_>> = Vec::new();

	for Module in ::Carrier::Mirror::Modules::All() {
		let Material: Vec<String> = ::Carrier::Mirror::Model::Material(&Module);

		let Refs: Vec<&str> = Material.iter().map(|Each| Each.as_str()).collect();

		let Digest =
			::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&Refs);

		Jobs.push(::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(Module.Path),
			Producer,
			Renderer: "Codegen::Generator::TypeScriptMirror::Render/1",
			Material: Digest,
			Render: Box::new(move || {
				Render_Module(&Module)
					.map(String::into_bytes)
					.map_err(RuntimeErrorEnum::Manifest)
			}),
		});
	}

	::CodegenOutput::Output::Batch::Bytes(LandRoot, DryRun, Jobs)
}

/// Render one Carrier mirror module through the typed TypeScript composer.
pub fn Render_Module(
	Module: &::Carrier::Mirror::Model::Module,
) -> Result<String, String> {
	super::TypeScriptMirror::Render::Fn(Module)
}

pub mod Render;

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
