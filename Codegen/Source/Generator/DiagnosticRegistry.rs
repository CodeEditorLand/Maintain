//! # Codegen::Generator::DiagnosticRegistry: project the authored diagnostic code registry to Common TypeScript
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
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance lines).
//! - Each module probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` before rendering; a hit whose existing output still
//!   has its recorded SHA-256 skips rendering and writing, and a miss renders,
//!   writes verbatim through `Hosted::File::WriteChanged` (or compares on a dry
//!   run) and records the pre-render marker on a real run.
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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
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

	let Changed = ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&At,
		Producer,
		"Codegen::Generator::DiagnosticRegistry::RenderTypeScript/1",
		&Material,
		DryRun,
		"diagnostic registry projection",
		|| Hosted::Diagnostic::CodeRegistry::Render_TypeScript(),
	)?;

	let ConstantsChanged = ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&ConstantsAt,
		Producer,
		"Codegen::Generator::DiagnosticRegistry::RenderTypeScriptConstants/1",
		&Material,
		DryRun,
		"diagnostic registry constants projection",
		|| Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants(),
	)?;

	Ok(Changed || ConstantsChanged)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
