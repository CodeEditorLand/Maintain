//! # Test::Substitute::Support::DispatchContext: a context whose handlers fail safely without touching the tree: the store is absent, the contract file is absent and the Rest binary is absent

/// A context whose handlers fail safely without touching the tree: the store
/// is absent, the contract file is absent and the Rest binary is absent.
pub(crate) fn Fn()
-> (Substitute::Contract::Context::ContractContextRowType, PathBuf) {
	let Root =
		TestSupport::Scratch::Dir::Fn("maintain-substitute-dispatch", "tree");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Root.join("Knowledge.redb");

	Fixture.Rest = Root.join("Rest-absent").display().to_string();

	Fixture.Root = Root.clone();

	(Fixture, Root)
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Substitute;
