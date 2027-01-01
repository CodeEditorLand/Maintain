//! # Test::Export::Support::DispatchContext: A context whose handlers either finish without side effects or fail before touching the tree: the web dispersion skips the Tauri build and the absent store short-circuits the junction checks.

/// A context whose handlers either finish without side effects or fail before
/// touching the tree: the web dispersion skips the Tauri build and the absent
/// store short-circuits the junction checks.
pub(crate) fn Fn() -> (Context, PathBuf) {

	let Root =
		TestSupport::Scratch::Dir::Fn("maintain-export-dispatch", "tree");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Root.join("Knowledge.redb");

	Fixture.Profile = String::from("web-browser");

	Fixture.Rest = Root.join("Rest-absent").display().to_string();

	Fixture.Root = Root.clone();

	(Fixture, Root)
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Export::Contract::Context::ContractContextRowType as Context;
