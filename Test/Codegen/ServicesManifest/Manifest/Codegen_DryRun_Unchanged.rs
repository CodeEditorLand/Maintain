//! # Test::Codegen::ServicesManifest::Manifest::Codegen_DryRun_Unchanged: The committed Services declarations equal the generator output.

/// The committed Services declarations equal the generator output.
#[test]
fn Fn() {
	let (Root, _) = crate::Support::Load::Fn();

	assert!(
		!Services::Run::Fn(&Root, true).expect("services dry run"),
		"Services.d.ts is out of date; run Maintain Codegen Services"
	);
}

use std::collections::BTreeSet;

use ::Codegen::Generator::Services;
use ::Runtime::Root;
use LibraryMaintain::{Gate};
