//! # Test::Validate::Incremental::Outcome::cli_accepts_full_release_outcomes_and_jsonl_flags: CLI accepts full release outcomes and JSONL flags.

/// CLI accepts full release outcomes and JSONL flags.
#[test]
fn cli_accepts_full_release_outcomes_and_jsonl_flags() {
	use clap::Parser;
	use LibraryMaintain::CLI::{
		Root::CLIRootRow as CLIRoot,
		Verb::CLIVerbEnumType as Verb,
	};

	let Validate = CLIRoot::try_parse_from([
		"Maintain",
		"Validate",
		"--Full",
		"--Release",
		"--Outcomes",
		"--JSONL",
	])
	.expect("Validate full/release/outcomes/jsonl parse");

	match Validate.Verb {
		Some(Verb::Validate { Full, Release, Outcomes, JSONL, .. }) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSONL);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}

	let Gate = CLIRoot::try_parse_from([
		"Maintain",
		"Gate",
		"--Full",
		"--Release",
		"--Outcomes",
		"--JSON",
		"--JSONL",
	])
	.expect("Gate full/release/outcomes/json/jsonl parse");

	match Gate.Verb {
		Some(Verb::Gate { Full, Release, Outcomes, JSON, JSONL, .. }) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSON);

			assert!(JSONL);
		},

		Other => panic!("expected Gate verb, got {Other:?}"),
	}

	let Regenerate = CLIRoot::try_parse_from([
		"Maintain",
		"Regenerate",
		"--Full",
		"--Release",
		"--Outcomes",
		"--JSON",
		"--JSONL",
	])
	.expect("Regenerate full/release/outcomes/json/jsonl parse");

	match Regenerate.Verb {
		Some(Verb::Regenerate {
			Full, Release, Outcomes, JSON, JSONL, ..
		}) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSON);

			assert!(JSONL);
		},

		Other => panic!("expected Regenerate verb, got {Other:?}"),
	}
}
