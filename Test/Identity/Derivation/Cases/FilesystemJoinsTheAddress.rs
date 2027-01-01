//! # Test::Identity::Derivation::Cases::FilesystemJoinsTheAddress: Assert the filesystem projection joins the address with hyphens.

/// Assert the filesystem projection joins the address with hyphens.
#[test]
fn FilesystemJoinsTheAddress() {

	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::RenderProjection::Filesystem(Address()),

			&Each.Identity,

			&Each.Build
		),

		"Maintain-CLI-Native-Candidate-0.0.\
		 1-aarch64-apple-darwin-Executable-957d875d139f"
	);
}

use Identity::Render;

use crate::Support::{Address::Fn as Address, Cases::Fn as Cases};
