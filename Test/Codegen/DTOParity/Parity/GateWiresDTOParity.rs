//! # Test::Codegen::DTOParity::Parity::GateWiresDTOParity: `Gate::Fn` wires the DTO parity check.

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};

/// `Gate::Fn` wires the DTO parity check.
#[test]
fn Fn() {
	let Text = std::fs::read_to_string(
		crate::Support::RepoRoot::Fn().join("Element/Maintain/Configuration/Source/Gate.rs"),
	)
	.expect("Gate.rs");

	assert!(Text.contains("\"DTOParity\""), "DTOParity is not wired");
}
