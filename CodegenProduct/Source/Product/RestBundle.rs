//! # CodegenProduct::Product::RestBundle: emit the Rest bundle manifest TypeScript projection
//!
//! ## Contract
//!
//! - `Fn(LandRoot, DryRun) -> Result<bool, String>`: renders
//!   `Element/Common/TypeScript/Generated/RestBundle.ts` from the Rest bundle
//!   owner `Rest::Bundle::Manifest::Schema::Project::Fn`, writes it through
//!   `Hosted::File::Writes::WriteChanged` only when bytes differ, and returns whether
//!   the file changed (or would change on a dry run).
//! - `MUST` derive every byte from the Rest bundle manifest schema owner; no
//!   manifest schema, field list or validator is authored here.
//!
//! ## Limits
//!
//! - Does not verify bundle files; `Rest::Bundle::Manifest::Verify` and Sky's
//!   shell copy own that.

/// Emit the generated Rest bundle manifest TypeScript projection.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> Result<bool, String> {
	let At = LandRoot.join("Element/Common/TypeScript/Generated/RestBundle.ts");

	let Text = Rest::Bundle::Manifest::Schema::Project();

	if DryRun {
		return Ok(std::fs::read_to_string(&At)
			.map(|Existing| Existing != Text)
			.unwrap_or(true));
	}

	Hosted::File::Writes::WriteChanged::Fn(&At, &Text).map_err(|Each| {
		format!("rest bundle projection {}: {Each}", At.display())
	})
}

use std::path::Path;
