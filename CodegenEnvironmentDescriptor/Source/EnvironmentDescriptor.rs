//! # CodegenEnvironmentDescriptor::EnvironmentDescriptor: project the Common environment descriptor to TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the typed
//!   TypeScript projection
//!   `Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts` through
//!   `Common::EnvironmentDescriptor::Project::Fn`, write it only when its bytes
//!   differ and `DryRun` is false, and return whether the file changed.
//! - `MUST` consume the one Common `EnvironmentDescriptor::{Schema, Project}`
//!   owner through the declared `Common` dependency (mechanism: the `Common`
//!   workspace dependency; no second schema, field list, decoder or profile
//!   projection is authored here, and no cross-Element `#[path]` source
//!   inclusion exists).
//! - `MUST` write the renderer bytes verbatim so the checked-in projection is
//!   byte-identical to the Common drift test (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderer owns the canonical provenance line).
//! - The projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical Common schema, project and
//!   layout source material, renderer identity and producer before rendering; a
//!   hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, and a miss renders, writes verbatim through
//!   `Hosted::File::WriteChanged` (or compares on a dry run) and records the
//!   pre-render marker on a real run.
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not resolve the descriptor at runtime; Mountain
//!   `EnvironmentDescriptor::Resolve` owns resolution and Common
//!   `EnvironmentDescriptor::Schema` owns the wire shape.
//! - No post-formatting step: the renderer output is already Prettier-clean and
//!   LF-terminated.

/// Emit the generated TypeScript environment-descriptor projection.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let At = LandRoot
		.join("Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts");

	let Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Material(
		&[
			&::Generator::Codegen::Engine::Emit::Skip::Digest_File(
				&LandRoot.join(
					"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Schema.rs",
				),
			),

			&::Generator::Codegen::Engine::Emit::Skip::Digest_File(
				&LandRoot.join(
					"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",
				),
			),

			&::Generator::Provenance::Digest::Tree::Directory::Fn(&LandRoot.join(
				"Element/Common/Configuration/Source/Domain/Profile/Layout",
			))
			.map(|(SHA, _)| SHA)
			.unwrap_or_default(),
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
		Common::EnvironmentDescriptor::Project::Fn,
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
