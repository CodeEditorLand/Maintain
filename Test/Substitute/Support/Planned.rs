//! # Test::Substitute::Support::Planned: The planned steps for `Procedure/Substitute`, read from

/// The planned steps for `Procedure/Substitute`, read from
/// `Store::Workflow::Port::Defaults`.
pub(crate) fn Fn() -> Vec<Store::Workflow::Step::Type> {

	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Substitute")
		.expect("the substitute port is declared");

	Store::Workflow::Procedure::Plan::Fn(
		&Port,

		"Substitute",

		"terminalService@vs/terminal.ts",
	)
	.expect("plans the substitute steps")
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
