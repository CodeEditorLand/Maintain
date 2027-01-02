//! # Test::Infer::Support::DispatchContext: a context whose handlers fail safely without touching the tree: the root has no upstream checkout, the store is absent and the Rest binary is absent

/// A context whose handlers fail safely without touching the tree: the root
/// has no upstream checkout, the store is absent and the Rest binary is absent.
pub(crate) fn Fn() -> (Infer::Contract::Context::ContractContextRowType, PathBuf)
{
	let Root = TestSupport::Scratch::Dir::Fn("maintain-infer-dispatch", "tree");

	let Fixture = Infer::Contract::Context::ContractContextRowType {
		Environment: Vec::new(),

		Knowledge: Root.join("Knowledge.redb"),

		Profile: String::from("Infer"),

		Rest: Root.join("Rest-absent").display().to_string(),

		Root: Root.clone(),
	};

	(Fixture, Root)
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Infer;
