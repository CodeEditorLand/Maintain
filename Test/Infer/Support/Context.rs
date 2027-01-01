//! # Test::Infer::Support::Context: The fixture context the handlers digest.

/// The fixture context the handlers digest.
pub(crate) fn Fn() -> Infer::Contract::Context::ContractContextRowType {
	Infer::Contract::Context::ContractContextRowType {
		Environment: Vec::new(),

		Knowledge: PathBuf::from("Knowledge.redb"),

		// The test binary runs from the package root (`Element/Maintain`), so
		// `../..` is the Land root that carries the pinned upstream.
		Profile: String::from("Infer"),

		Rest: String::from("Rest"),

		Root: PathBuf::from("../.."),
	}
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Infer;
