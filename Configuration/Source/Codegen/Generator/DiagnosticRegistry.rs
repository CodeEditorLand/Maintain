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

	let Producer = "Maintain Codegen DiagnosticRegistry";

	let TypeScriptPath =
		"Element/Common/TypeScript/Function/DiagnosticRegistry.ts";

	let Changed = Emit::Write::Fn(
		&LandRoot.join(TypeScriptPath),

		&TypeScriptText,

		Producer,

		DryRun,

		None,
	)?
	.Changed;

	Ok(Changed)
}

use std::path::Path;

use crate::{Codegen::Engine::Emit, Runtime::Error::Result::Type};
