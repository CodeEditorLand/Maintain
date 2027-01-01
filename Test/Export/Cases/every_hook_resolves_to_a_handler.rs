//! # Test::Export::Cases::every_hook_resolves_to_a_handler: Assert every export hook name owned by `Store::Workflow::Procedure::Export_Handlers::Const` resolves to a handler.

/// Assert every export hook name resolves to a handler.
#[test]
fn Every_Hook_Resolves_To_A_Handler() {

	for &Hook in Store::Workflow::Procedure::Export_Handlers::Const {
		assert!(Handler_For(Hook).is_some(), "Handler_For resolves `{Hook}`");
	}
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
