//! # Derivation::Catalog::Test::File_Artifact_Probe: probe the file-artifact stage cache for an identity
//!
//! ## Contract
//!
//! - `Fn(Root, Input, Derived, Identity) -> Hosted::Stage::Cache::Probe`: probes the stage cache using `Verify_Stage_Outputs` for the file artifact fixture.
//!
//! ## Limits
//!
//! - Test-only helper.

pub(super) fn Fn(
	Root: &Path,

	Input: &FileArtifactInput,

	Derived: &Hosted::Derivation::Outcome<FileArtifactOutput>,

	Identity: &Hosted::Stage::Cache::Identity,
) -> Hosted::Stage::Cache::Probe {
	Hosted::Stage::Cache::Probe(
		&Hosted::Stage::Cache::Manager_Of(Root),
		Identity,
		|Outputs| {
			Hosted::Derivation::Verify_Stage_Outputs::<FileArtifactDomain>(
				Root,
				Input,
				&Derived.Value,
				Outputs,
			)
		},
	)
}

use std::path::Path;

use super::File_Artifact::{Domain as FileArtifactDomain, Input as FileArtifactInput, Output as FileArtifactOutput};
