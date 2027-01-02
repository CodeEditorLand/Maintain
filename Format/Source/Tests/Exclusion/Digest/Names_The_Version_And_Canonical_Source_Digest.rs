//! # Format::Tests::Exclusion::Digest::Names_The_Version_And_Canonical_Source_Digest: Assert the exclusion mirrors carry the versioned canonical source identity.

/// Assert the mirror version names the stage and the descriptor digest is
/// stable and canonical.
#[test]
fn Names_The_Version_And_Canonical_Source_Digest() {
	assert_eq!(
		crate::Exclusion::Digest::Version,
		"Maintain.Format.Exclusion@1",
		"the exclusion mirror version names the stage"
	);

	let LandRoot = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..")
		.join("..");

	assert!(
		LandRoot
			.join("Element")
			.join("Maintain")
			.join("Format")
			.join("Source")
			.join("Exclusion.rs")
			.is_file(),
		"the semantic digest reads the authored descriptor under the Land root"
	);

	let First = crate::Exclusion::Digest::Source(&LandRoot);

	let Second = crate::Exclusion::Digest::Source(&LandRoot);

	assert_eq!(First, Second, "the source digest is stable across calls");

	assert!(
		Hosted::Digest::Is_Canonical::Fn(&First),
		"the source digest is a canonical lower-case SHA-256: {First}"
	);
}

use std::path::PathBuf;
