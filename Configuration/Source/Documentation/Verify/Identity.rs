//! # Documentation::Verify::Identity: one tree's verification cache identity
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Active, Wanted) -> Result<Identity, String>`: builds
//!   the `Validate::Incremental` verification identity for one tree from:
//!   - the tree's source/input digest (`Render::Input::Fn` for an Element tree,
//!     `Render::Aggregate::Input` for the aggregate tree);
//!   - the digest of the full published output tree (`doc/` via
//!     `Hosted::Digest::Tree::Directory`), so any edited or added output file
//!     invalidates the cached pass and publish verification;
//!   - the configuration digest over the active rustdoc version and the
//!     `_headers` policy bytes, so a toolchain or policy change invalidates it.
//! - `MUST` return `Err` when the tree's input cannot be fingerprinted or a
//!   verified output file cannot be read, so the caller runs the uncached check.
//!
//! ## Limits
//!
//! - Output fingerprint walks the tree's own `doc/` directory through the shared
//!   tree-digest owner; it never touches another tree or a cargo target dir.

/// Build one tree's verification cache identity.
pub fn Fn(
	LandRoot:&Path,
	Target:&DocumentationScope,
	Active:&str,
	Wanted:&str,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Input = match Target.Name.as_str() {
		crate::Documentation::Render::Aggregate::Const => {
			crate::Documentation::Render::Aggregate::Input(LandRoot)
		},

		_ => crate::Documentation::Render::Input::Fn(LandRoot, Target),
	}
	.map_err(|Why| Why.to_string())?;

	let Doc = Target
		.Directory
		.join(::DocumentationCore::Tree::Path)
		.join("doc");

	let (Files_Digest, _) = Hosted::Digest::Tree::Directory(&Doc)
		.map_err(|Why| format!("doc tree: {Why}"))?;

	let Output = Hosted::Stage::Digest_Parts(&[
		"documentation-verify-output/2",
		Files_Digest.as_str(),
	]);

	let Policy_Digest = Hosted::Digest::Bytes::Fn(Wanted.as_bytes());

	let Stage = crate::Documentation::Verify::Stage;

	let Configuration = Incremental::Configuration_Digest(
		Stage,
		&Target.Name,
		&[
			("rustdoc", Active),
			("policy", Policy_Digest.as_str()),
		],
	);

	let Generator = Incremental::Generator_Digest(Stage, &Target.Name, &[]);

	Incremental::Identity_From_Digests(
		&Incremental::Namespace_Of(Stage),
		Stage,
		&Target.Name,
		&Input,
		&Output,
		&Generator,
		&Configuration,
	)
}

use std::path::Path;

use ::DocumentationCore::Scope::DocumentationScope;

use crate::Validate::Incremental;
