//! # Test::Knowledge::ExtractorEnvironment::Command::Command_Keybinding_Registrars_Are_Not_Read: `Derive::Command::Extract` does not classify keybinding registrars or resolve identifier identities

/// Derive::Command::Extract Limits: it does not classify registrar functions
/// outside `registerCommand` / `registerCommandAlias` / `appendMenuItem` and
/// does not resolve an identifier identity. `windowActions.ts` calls
/// `KeybindingsRegistry.registerCommandAndKeybindingRule` twice (lines 484 and
/// 494) with a `const` `id`; those calls are in `Unresolved` and no
/// `Registration` row names them.
#[test]
#[ignore = "Derive::Command::Extract Limits: registerCommandAndKeybindingRule is not classified"]
fn Command_Keybinding_Registrars_Are_Not_Read() {
	assert!(
		CommandExtract::Fn::Fn(
			&crate::Support::Pinned::Fn(
				"vs/workbench/browser/actions/windowActions.ts"
			),
			"windowActions.ts"
		)
		.expect("the module is extracted")
		.Registration
		.iter()
		.any(|Each| {
			Each.Command
				== "workbench.action.quickOpenNavigateNextInRecentFilesPicker"
		}),
		"the keybinding rule's id would be read when the registrar is classified and the const resolved"
	);
}

use ::Derive::Command::Extract;
