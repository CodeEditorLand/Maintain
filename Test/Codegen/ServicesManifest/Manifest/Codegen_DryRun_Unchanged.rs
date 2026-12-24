//! # Test::Codegen::ServicesManifest::Manifest::Codegen_DryRun_Unchanged: The committed Services declarations equal the generator output.

use std::collections::BTreeSet;

use LibraryMaintain::{Codegen::Generator::Services, Gate, Runtime::Root};

/// The committed Services declarations equal the generator output.
#[test]
fn Fn() {
	let (Root, _) = crate::Support::Load::Fn();

	let Changed = Services::Run::Fn(&Root, true).expect("services dry run");

	assert!(
		!Changed,
		"Services.d.ts is out of date; run Maintain Codegen Services"
	);
}
