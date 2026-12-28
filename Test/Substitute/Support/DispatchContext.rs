//! # Test::Substitute::Support::DispatchContext: A context whose handlers fail safely without touching the tree: the store

/// A context whose handlers fail safely without touching the tree: the store
/// is absent, the contract file is absent and the Rest binary is absent.
pub(crate) fn Fn() -> (Substitute::Contract::Context::Struct, PathBuf) {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-dispatch-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Root.join("Knowledge.redb");

	Fixture.Rest = Root.join("Rest-absent").display().to_string();

	Fixture.Root = Root.clone();

	(Fixture, Root)
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
