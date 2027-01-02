//! # Template::Tests::Run::Input_Digest_Is_Stable_And_Canonical: Assert the index semantic input digest is stable and canonical.

/// Assert the index semantic input digest is stable across calls and a
/// canonical lower-case SHA-256.
#[test]
fn Input_Digest_Is_Stable_And_Canonical() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let First = crate::Template::Run::Fn::Input_Digest(&Root);

	let Second = crate::Template::Run::Fn::Input_Digest(&Root);

	assert_eq!(First, Second, "the input digest is stable across calls");

	assert!(
		Hosted::Digest::Is_Canonical::Fn(&First),
		"the input digest is a canonical lower-case SHA-256: {First}"
	);
}

use std::path::PathBuf;
