//! # Test::Validate::Selection::CLI::cli_accepts_shard_flag_on_validate_gate_and_test: CLI accepts shard flag on validate gate and test.

/// CLI accepts shard flag on validate gate and test.
#[test]
fn cli_accepts_shard_flag_on_validate_gate_and_test() {
	use clap::Parser;
	use LibraryMaintain::CLI::{
		Root::CLIRootRow as CLIRoot,
		Verb::CLIVerbEnumType as Verb,
	};

	let Parsed = CLIRoot::try_parse_from([
		"Maintain",
		"Validate",
		"--Shard",
		"Contract,Upstream",
		"--Plan",
	])
	.expect("Validate --Shard parses");

	match Parsed.Verb {
		Some(Verb::Validate { Shard, .. }) => {
			assert_eq!(Shard, vec!["Contract", "Upstream"]);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}

	let Gate = CLIRoot::try_parse_from([
		"Maintain", "Gate", "--Shard", "Contract", "--Plan",
	])
	.expect("Gate --Shard parses");

	match Gate.Verb {
		Some(Verb::Gate { Shard, .. }) => {
			assert_eq!(Shard, vec!["Contract"]);
		},

		Other => panic!("expected Gate verb, got {Other:?}"),
	}

	let Test = CLIRoot::try_parse_from([
		"Maintain", "Test", "--Shard", "Derived", "--Plan",
	])
	.expect("Test --Shard parses");

	match Test.Verb {
		Some(Verb::Test { Shard, .. }) => {
			assert_eq!(Shard, vec!["Derived"]);
		},

		Other => panic!("expected Test verb, got {Other:?}"),
	}
}
