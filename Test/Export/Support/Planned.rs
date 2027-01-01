//! # Test::Export::Support::Planned: The planned steps for `Procedure/Export`.

/// The planned steps for `Procedure/Export`.
pub(crate) fn Fn() -> Vec<Store::Workflow::Step::Type> {

	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	Store::Workflow::Procedure::Plan::Fn(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps")
}
