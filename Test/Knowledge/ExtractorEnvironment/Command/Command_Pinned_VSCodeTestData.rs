//! # Test::Knowledge::ExtractorEnvironment::Command::Command_Pinned_VSCodeTestData: VS Code's own command test data feeds the extractor: the ids its `commands.test.ts` registers are read from the pinned test module

/// VS Code's own command test data feeds the extractor: the ids its
/// `commands.test.ts` registers are read from the pinned test module.
#[test]
#[ignore = "Derive::Command::Extract Limits: calls inside function bodies (VS Code test() callbacks) are not read"]
fn Command_Pinned_VSCodeTestData() {
	let Text = crate::Support::Pinned::Fn(
		"vs/platform/commands/test/common/commands.test.ts",
	);

	let Found = CommandExtract::Fn::Fn(&Text, "commands.test.ts")
		.expect("the pinned test module is extracted");

	let IDs: Vec<&str> = Found
		.Registration
		.iter()
		.filter(|Each| Each.Kind == "Command")
		.map(|Each| Each.Command.as_str())
		.collect();

	for Expected in ["foo", "test", "test2"] {
		assert!(
			IDs.contains(&Expected),
			"VS Code test-data command `{Expected}` is read (got {IDs:?})"
		);
	}
}

use ::Derive::Command::Extract;
