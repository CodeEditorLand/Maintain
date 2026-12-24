//! # Test::Codegen::DTOGenerator::Manifest::GeneratedOutputsAreFresh: The committed outputs equal a fresh generator render.

use std::path::PathBuf;

use LibraryMaintain::{Codegen, Derive};

/// The committed outputs equal a fresh generator render.
#[test]
fn Fn() {
	let Changed =
		Codegen::Generator::DTO::Fn::Fn(&crate::Support::RepoRoot::Fn(), true)
			.expect("Codegen::Generator::DTO dry run");

	assert!(!Changed, "generated DTO outputs differ from a fresh render");
}
