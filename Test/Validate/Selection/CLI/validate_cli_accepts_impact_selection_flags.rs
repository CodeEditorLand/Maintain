//! # Test::Validate::Selection::CLI::validate_cli_accepts_impact_selection_flags: Validate CLI accepts impact selection flags.

/// Validate CLI accepts impact selection flags.
#[test]
fn validate_cli_accepts_impact_selection_flags() {

	use clap::Parser;

	use LibraryMaintain::CLI::{Root::CLIRootRow as CLIRoot, Verb::CLIVerbEnumType as Verb};

	let Parsed = CLIRoot::try_parse_from([
		"Maintain",

		"Validate",

		"--Changed",

		"--Affected",

		"a.rs,b.rs",

		"--Owner",

		"Maintain",

		"--Generator",

		"Maintain.Codegen.Endpoint",

		"--Plan",

		"--JSON",
	])
	.expect("Validate selection flags parse");

	match Parsed.Verb {
		Some(Verb::Validate {
			Changed,
			Affected,
			Owner,
			Generator,
			Plan,
			JSON,
			..
		}) => {
			assert!(Changed);

			assert_eq!(Affected, vec!["a.rs", "b.rs"]);

			assert_eq!(Owner, vec!["Maintain"]);

			assert_eq!(Generator, vec!["Maintain.Codegen.Endpoint"]);

			assert!(Plan);

			assert!(JSON);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}
}
