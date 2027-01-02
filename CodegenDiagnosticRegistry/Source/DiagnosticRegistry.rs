//! # CodegenDiagnosticRegistry::DiagnosticRegistry: project the authored diagnostic code registry to Common TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the closed
//!   TypeScript diagnostic registry from
//!   `Hosted::Diagnostic::CodeRegistry::Render_TypeScript()` and the compact
//!   constants module from
//!   `Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants()`, write
//!   `Element/Common/TypeScript/Function/DiagnosticRegistry.ts` and
//!   `Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts` only
//!   when their bytes differ and `DryRun` is false, and return whether either
//!   file changed.
//! - `MUST` derive every byte from the one authored diagnostic row table in
//!   `Substrate/Hosted/Source/Diagnostic.rs` (mechanism: the Hosted renderers
//!   are the only source of text; no code, severity, summary or template is
//!   repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in registry and
//!   constants module stay byte-identical to the Hosted drift tests (mechanism:
//!   `Hosted::File::Writes::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance lines).
//! - Each module probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Verbatim`/`Emit::Skip::Begin` before rendering; a hit
//!   whose existing output still has its recorded SHA-256 skips rendering and
//!   writing, missed modules render concurrently on the bounded ordered pool,
//!   then write verbatim through `Hosted::File::Writes::WriteChanged` in declaration
//!   order (or compare on a dry run) and record their pre-render markers on a
//!   real run.
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate codes; `Hosted::Diagnostic::CodeRegistry` owns
//!   the authored rows, its `TypeScript_Registry_Matches_Authored_Rows` test
//!   checks the rendered rows, and Common's `DiagnosticRegistry` test target
//!   checks the checked-in artifacts against the Hosted renderer.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.
//!
//! Schema index: `DiagnosticRegistry` declares the generated diagnostic code
//! registry projection.

/// Emit the generated TypeScript diagnostic registry and its compact constants.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let At = LandRoot
		.join("Element/Common/TypeScript/Function/DiagnosticRegistry.ts");

	let ConstantsAt = LandRoot.join(
		"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
	);

	let Producer = "Maintain Codegen DiagnosticRegistry";

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			"diagnostic-registry",
		]);

	::CodegenOutput::Output::Batch::Verbatim(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Verbatim_Job {
				At,
				Producer,
				Renderer: "Codegen::Generator::DiagnosticRegistry::RenderTypeScript/1",
				Material: Material.clone(),
				Label: "diagnostic registry projection",
				Render: Box::new(|| {
					Hosted::Diagnostic::CodeRegistry::Render_TypeScript()
				}),
			},
			::CodegenOutput::Output::Batch::Verbatim_Job {
				At: ConstantsAt,
				Producer,
				Renderer: "Codegen::Generator::DiagnosticRegistry::RenderTypeScriptConstants/1",
				Material,
				Label: "diagnostic registry constants projection",
				Render: Box::new(|| {
					Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants()
				}),
			},
		],
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
