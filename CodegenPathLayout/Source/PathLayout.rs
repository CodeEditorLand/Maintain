//! # CodegenPathLayout::PathLayout: project the typed path layout to TypeScript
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
//! - The projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical layout-owner source digest,
//!   renderer identity and producer before rendering; a hit whose existing
//!   output still has its recorded SHA-256 skips rendering and writing, and a
//!   miss renders, writes verbatim (or compares on a dry run) and records the
//!   pre-render marker on a real run.
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate rows; `Common::Profile::Layout` owns the
//!   table, validator and renderer.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.

/// Emit the generated TypeScript path-layout projection.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	Common::Profile::Layout::Validate::Fn().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("path-layout table: {Cause}"))
	})?;

	let At = LandRoot.join("Element/Common/TypeScript/Generated/PathLayout.ts");

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&::Generator::Provenance::Digest::Tree::Directory::Fn(&LandRoot.join(
				"Element/Common/Configuration/Source/Domain/Profile/Layout",
			))
			.map(|(SHA, _)| SHA)
			.unwrap_or_default(),
		]);

	::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&At,
		"Maintain Codegen PathLayout",
		"Codegen::Generator::PathLayout::RenderTypeScript/1",
		&Material,
		DryRun,
		"path-layout projection",
		Common::Profile::Layout::Project::Fn,
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
