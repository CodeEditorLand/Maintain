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
//! - The projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical Mountain schema/project source
//!   material, renderer identity and producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering and
//!   writing, and a miss renders, writes verbatim through
//!   `Hosted::File::WriteChanged` (or compares on a dry run) and records the
//!   pre-render marker on a real run.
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
	let At = LandRoot
		.join("Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts");

	let Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Material(
		&[
			&::Generator::Codegen::Engine::Emit::Skip::Digest_File(
				&LandRoot.join(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Schema.rs",
				),
			),

			&::Generator::Codegen::Engine::Emit::Skip::Digest_File(
				&LandRoot.join(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Project.rs",
				),
			),
		],
	);

	::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&At,
		"Maintain Codegen EnvironmentDescriptor",
		"Codegen::Generator::EnvironmentDescriptor::RenderTypeScript/1",
		&Material,
		DryRun,
		"environment-descriptor projection",
		Project::Fn,
	)
}

#[path = "../../../../Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Schema.rs"]
mod Schema;

#[path = "../../../../Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Project.rs"]
mod Project;

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
