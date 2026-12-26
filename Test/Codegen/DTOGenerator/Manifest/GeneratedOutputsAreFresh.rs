//! # Test::Codegen::DTOGenerator::Manifest::GeneratedOutputsAreFresh: The committed outputs equal a fresh generator render.

/// The committed outputs equal a fresh generator render.
#[test]
fn Fn() {

	assert!(
		!Codegen::Generator::DTO::Fn::Fn(&crate::Support::RepoRoot::Fn(), true)
			.expect("Codegen::Generator::DTO dry run"),

		"generated DTO outputs differ from a fresh render"
	);
}

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};
