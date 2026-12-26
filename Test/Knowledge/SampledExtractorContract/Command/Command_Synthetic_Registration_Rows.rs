//! # Test::Knowledge::SampledExtractorContract::Command::Command_Synthetic_Registration_Rows: A synthetic command module shows the extractor rows: string-literal

/// A synthetic command module shows the extractor rows: string-literal
/// registrations and aliases are read in source order, an identifier identity
/// is reported unresolved, and a call inside a function body is not read.
#[test]
fn Fn() {

	let Found = CommandExtract::Fn::Fn(
		concat!(
			"CommandsRegistry.registerCommand('fixture.one');\n",

			"CommandsRegistry.registerCommandAlias('fixture.alias', \
		 'fixture.one');\n",
			"CommandsRegistry.registerCommand(dynamicId);\n",

			"function registerNested() {\n",

			"	CommandsRegistry.registerCommand('fixture.nested');\n",

			"}\n",

			"MenuRegistry.appendMenuItem(MenuId.File, { command: { id: \
		 'fixture.menu' } });\n",
		),

		"Fixture.ts",
	)
	.expect("the fixture parses");

	let IDs:Vec<&str> =
		Found.Registration.iter().map(|Each| Each.Command.as_str()).collect();

	assert_eq!(
		IDs,

		vec!["fixture.one", "fixture.alias"],

		"top-level literal registrations are read in source order"
	);

	assert!(
		Found.Registration.iter().any(|Each| {
			Each.Kind == "Alias"
				&& Each.Detail.as_deref() == Some("fixture.one")
		}),

		"an alias keeps its target"
	);

	assert!(
		Found
			.Contribution
			.iter()
			.any(|Each| Each.Menu == "File" && Each.Command == "fixture.menu"),

		"a menu contribution keeps its menu and command"
	);

	assert!(
		Found.Unresolved.iter().any(|Each| {
			Each.contains("registerCommand")

				&& Each.contains("not a string literal")
		}),

		"the identifier identity is reported unresolved"
	);

	assert!(
		!Found.Registration.iter().any(|Each| Each.Command == "fixture.nested"),

		"a call inside a function body is not read"
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
