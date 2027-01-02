//! # Documentation::Render::Identity: the content address of one rustdoc tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Active, Input_Digest) -> ErrorResultType<Identity>`:
//!   the shared `Hosted::Stage::Cache::Identity` for one tree, keyed by the
//!   tree name, generator identity, input digest, and a configuration digest
//!   over the stage, tree, active rustdoc version and `_headers` policy bytes.
//! - `MUST` include the policy and rustdoc version in the configuration so a
//!   policy edit or toolchain change misses instead of leaving a stale tree.
//!
//! ## Limits
//!
//! - Builds identity only; probing, recording and building belong to `Step`.

/// Semantic generator identity of the rustdoc tree stage; bump when tree
/// rendering semantics change (never on an unrelated package-version bump).
pub const Generator: &str = "Maintain.Documentation@1";

/// The content address of one rustdoc tree.
pub fn Fn(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
	Input_Digest: &str,
) -> ErrorResultType<Hosted::Stage::Cache::Identity> {
	let Policy = match ::DocumentationCore::Policy::Fn(LandRoot) {
		Ok(Text) => Text,

		Err(Cause) => return Err(RuntimeErrorEnum::Refused(Cause)),
	};

	let Policy_Digest = Hosted::Digest::Bytes::Fn(Policy.as_bytes());

	let Configuration =
		::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-documentation"),
			("tree", Target.Name.as_str()),
			("rustdoc", Active),
			("policy", Policy_Digest.as_str()),
		]);

	Ok(Hosted::Stage::Cache::Identity::New(
		"maintain-documentation",
		&Target.Name,
		Generator,
	)
	.With_Input(Input_Digest)
	.With_Configuration(&Configuration))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::DocumentationCore::Scope::DocumentationScope;
