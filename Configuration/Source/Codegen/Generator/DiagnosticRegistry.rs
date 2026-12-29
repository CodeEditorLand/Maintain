//! # Codegen::Generator::DiagnosticRegistry: project the authored diagnostic code registry to Common TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the closed
//!   TypeScript diagnostic registry from
//!   `Hosted::Diagnostic::CodeRegistry::Render_TypeScript()`, write
//!   `Element/Common/TypeScript/Function/DiagnosticRegistry.ts` only when its
//!   bytes differ and `DryRun` is false, and return whether the file changed.
//! - `MUST` derive every byte from the one authored diagnostic row table in
//!   `Substrate/Hosted/Source/Diagnostic.rs` (mechanism: the Hosted renderer is
//!   the only source of text; no code, severity or summary is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in registry stays
//!   byte-identical to the Hosted drift test (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderer owns the canonical provenance line).
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate codes; `Hosted::Diagnostic::CodeRegistry` owns
//!   the authored rows, and its `TypeScript_Registry_Matches_Authored_Rows`
//!   test plus the Common drift test check the checked-in artifact.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.
//!
//! Schema index: `DiagnosticRegistry` declares the generated diagnostic code
//! registry projection.

/// Emit the generated TypeScript diagnostic registry.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let TypeScriptText = Hosted::Diagnostic::CodeRegistry::Render_TypeScript();

	let At = LandRoot
		.join("Element/Common/TypeScript/Function/DiagnosticRegistry.ts");

	if DryRun {
		let Existing = std::fs::read_to_string(&At).ok();

		return Ok(Existing.as_deref() != Some(TypeScriptText.as_str()));
	}

	Hosted::File::WriteChanged::Fn(&At, &TypeScriptText).map_err(|Why| {
		Enum::Manifest(format!("diagnostic registry projection: {Why}"))
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
