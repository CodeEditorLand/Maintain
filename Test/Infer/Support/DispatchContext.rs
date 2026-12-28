//! # Test::Infer::Support::DispatchContext: A context whose handlers fail safely without touching the tree: the root

/// A context whose handlers fail safely without touching the tree: the root
/// has no upstream checkout, the store is absent and the Rest binary is absent.
pub(crate) fn Fn() -> (Infer::Contract::Context::Struct, PathBuf) {

	let Root = std::env::temp_dir()
		.join(format!("maintain-infer-dispatch-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Fixture = Infer::Contract::Context::Struct {
		Environment:Vec::new(),

		Knowledge:Root.join("Knowledge.redb"),

		Profile:String::from("Infer"),

		Rest:Root.join("Rest-absent").display().to_string(),

		Root:Root.clone(),
	};

	(Fixture, Root)
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Infer;
