//! # Test::Identity::Derivation::Cases::QualifiedIsTheStandardAddress: Assert the qualified projection is the standard address path.

/// Assert the qualified projection is the standard address path.
#[test]
fn QualifiedIsTheStandardAddress() {

	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::RenderProjection::Qualified(Address()),

			&Each.Identity,

			&Each.Build
		),

		"Maintain/CLI/Native/Candidate/0.0.1/aarch64-apple-darwin/Executable/\
		 957d875d139f"
	);
}

use Identity::Render;

use crate::Support::{Address::Fn as Address, Cases::Fn as Cases};
