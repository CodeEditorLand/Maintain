//! # Test::Export::Cases::every_hook_resolves_to_a_handler: Assert every export hook name resolves to a handler.

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;

/// Assert every export hook name resolves to a handler.
#[test]
fn Fn() {
	for Hook in [
		"resolve", "derive", "compile", "stage", "build", "package", "verify",
		"settle",
	] {
		assert!(
			Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}
}
