//! # Test::Infer::Support::Planned: The planned steps for `Procedure/Infer`.

/// The planned steps for `Procedure/Infer`.
pub(crate) fn Fn() -> Vec<Store::Workflow::Step::Type> {

	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Infer")
		.expect("the infer port is declared");

	Store::Workflow::Procedure::Plan::Fn(&Port, "Infer", "working-tree")
		.expect("plans the infer steps")
}

use std::path::PathBuf;

use LibraryMaintain::Build::Driver::Infer;
