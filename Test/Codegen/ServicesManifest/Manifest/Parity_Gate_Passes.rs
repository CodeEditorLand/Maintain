//! # Test::Codegen::ServicesManifest::Manifest::Parity_Gate_Passes: The parity gate accepts the committed manifest and generated file.

/// The parity gate accepts the committed manifest and generated file.
#[test]
fn Fn() {

	Gate::Check::Surface::Services_Parity::Fn()
		.expect("Services_Parity passes");
}

use std::collections::BTreeSet;

use LibraryMaintain::{Codegen::Generator::Services, Gate, Runtime::Root};
