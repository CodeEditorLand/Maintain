//! # Test::Codegen::ServicesManifest::Manifest::Manifest_Facts_Resolve: Every fact reference resolves and every fact member exists upstream.

/// Every fact reference resolves and every fact member exists upstream.
#[test]
fn Fn() {
	let (Root, Manifest) = crate::Support::Load::Fn();

	let (Services_Rows, Schemas) =
		Services::Facts::Fn(&Root).expect("fact rows");

	assert!(!Services_Rows.is_empty(), "services fact tree is non-empty");

	assert!(!Schemas.is_empty(), "schemas fact tree is non-empty");

	Services::Check::Validate::Fn(&Manifest, &Services_Rows, &Schemas)
		.expect("manifest facts resolve");
}

use std::collections::BTreeSet;

use ::Codegen::Generator::Services;
use ::Runtime::Root;
use LibraryMaintain::{Gate};
