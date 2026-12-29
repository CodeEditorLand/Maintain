//! # Codegen::Generator::EnvironmentDescriptor: project the Mountain descriptor to TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the typed
//!   TypeScript projection
//!   `Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts` through
//!   `Mountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Project::Fn`,
//!   write it only when its bytes differ and `DryRun` is false, and return
//!   whether the file changed.
//! - `MUST` compile the one Mountain `Schema` and `Project` owner sources
//!   directly (mechanism: `#[path]` module includes below; no second schema,
//!   field list, decoder or profile projection is authored here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projection is
//!   byte-identical to the Mountain drift test (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderer owns the canonical provenance line).
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not resolve the descriptor at runtime;
//!   `EnvironmentDescriptor::Resolve` owns resolution and `Schema` owns the
//!   wire shape.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.

/// Emit the generated TypeScript environment-descriptor projection.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let TypeScriptText = Project::Fn();

	if DryRun {
		let At = LandRoot.join(
			"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts",
		);

		let Existing = std::fs::read_to_string(&At).ok();

		return Ok(Existing.as_deref() != Some(TypeScriptText.as_str()));
	}

	Hosted::File::WriteChanged::Fn(
		&LandRoot.join(
			"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts",
		),
		&TypeScriptText,
	)
	.map_err(|Why| {
		Enum::Manifest(format!("environment-descriptor projection: {Why}"))
	})
}

#[path = "../../../../../Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Schema.rs"]
mod Schema;

#[path = "../../../../../Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Project.rs"]
mod Project;

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
