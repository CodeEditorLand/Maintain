//! # Test::Codegen::DTOParity::Parity::GateWiresDTOParity: `Gate::Fn` wires the DTO parity check.

/// `Gate::Fn` wires the DTO parity check.
#[test]
fn Fn() {

	assert!(
		std::fs::read_to_string(
			crate::Support::RepoRoot::Fn()
				.join("Element/Maintain/Configuration/Source/Gate.rs"),
		)
		.expect("Gate.rs")
		.contains("\"DTOParity\""),

		"DTOParity is not wired"
	);
}

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};
