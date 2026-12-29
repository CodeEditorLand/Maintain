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
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate codes; `Hosted::Diagnostic::CodeRegistry` owns
//!   the authored rows, and its `TypeScript_Registry_Matches_Authored_Rows`
//!   test plus the Common drift test check the checked-in artifacts.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.
//!
//! Schema index: `DiagnosticRegistry` declares the generated diagnostic code
//! registry projection.

/// Emit the generated TypeScript diagnostic registry and its compact constants.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let TypeScriptText = Hosted::Diagnostic::CodeRegistry::Render_TypeScript();

	let ConstantsText =
		Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants();

	let At = LandRoot
		.join("Element/Common/TypeScript/Function/DiagnosticRegistry.ts");

	let ConstantsAt = LandRoot.join(
		"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
	);

	if DryRun {
		let Existing = std::fs::read_to_string(&At).ok();

		let ExistingConstants = std::fs::read_to_string(&ConstantsAt).ok();

		return Ok(Existing.as_deref() != Some(TypeScriptText.as_str())
			|| ExistingConstants.as_deref() != Some(ConstantsText.as_str()));
	}

	let Changed =
		Hosted::File::WriteChanged::Fn(&At, &TypeScriptText).map_err(
			|Why| Enum::Manifest(format!("diagnostic registry projection: {Why}")),
		)?;

	let ConstantsChanged =
		Hosted::File::WriteChanged::Fn(&ConstantsAt, &ConstantsText).map_err(
			|Why| {
				Enum::Manifest(format!(
					"diagnostic registry constants projection: {Why}"
				))
			},
		)?;

	Ok(Changed || ConstantsChanged)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
