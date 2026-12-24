//! # Test::GenerationRegistry::Support::Ledger: Read and parse the generation ledger below `Root`.

/// Read and parse the generation ledger below `Root`.
pub(crate) fn Fn(Root:&Path) -> Gate::Generation::Model::Generation_Ledger::Struct {
	let At = Root.join("Element/Maintain/Model/Generation.json");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

	serde_json::from_str(&Text)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()))
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;
