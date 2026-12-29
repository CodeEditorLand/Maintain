//! # Codegen::Generator::PathLayout: project the typed path layout to TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Profile::Layout::Table::Rows::All`, render the typed TypeScript
//!   projection `Element/Common/TypeScript/Generated/PathLayout.ts` through
//!   `Common::Profile::Layout::Project::Fn`, write it only when its bytes
//!   differ and `DryRun` is false, and return whether the file changed.
//! - `MUST` derive every byte from `Common::Profile::Layout::Project::Fn`
//!   (mechanism: the Common renderer is the only source of text; no path entry,
//!   category, base or relative fragment is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projection is
//!   byte-identical to the Common drift test (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderer owns the canonical provenance line).
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate rows; `Common::Profile::Layout` owns the
//!   table, validator and renderer.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.

/// Emit the generated TypeScript path-layout projection.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	Common::Profile::Layout::Validate::Fn().map_err(|Cause| {
		Enum::Manifest(format!("path-layout table: {Cause}"))
	})?;

	let TypeScriptText = Common::Profile::Layout::Project::Fn();

	if DryRun {
		let At =
			LandRoot.join("Element/Common/TypeScript/Generated/PathLayout.ts");

		let Existing = std::fs::read_to_string(&At).ok();

		return Ok(Existing.as_deref() != Some(TypeScriptText.as_str()));
	}

	Hosted::File::WriteChanged::Fn(
		&LandRoot.join("Element/Common/TypeScript/Generated/PathLayout.ts"),
		&TypeScriptText,
	)
	.map_err(|Why| Enum::Manifest(format!("path-layout projection: {Why}")))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
