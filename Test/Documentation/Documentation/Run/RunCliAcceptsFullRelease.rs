//! # Test::Documentation::Documentation::Run::RunCliAcceptsFullRelease: RunCliAcceptsFullRelease

#[test]
fn RunCliAcceptsFullRelease() {
	use clap::Parser;
	use LibraryMaintain::CLI::{Root::Struct as CLIRoot, Verb::Enum as Verb};

	let Parsed = CLIRoot::try_parse_from([
		"Maintain",
		"Documentation",
		"Verify",
		"--Only",
		"Alpha,Beta",
		"--Full",
		"--Release",
		"--DryRun",
	])
	.expect("Documentation full/release flags parse");

	match Parsed.Verb {
		Some(Verb::Documentation {
			Operation,
			Only,
			DryRun,
			Full,
			Release,
		}) => {
			assert_eq!(
				Operation,
				Some(::DocumentationCore::Verb::Enum::Verify)
			);

			assert_eq!(Only, vec!["Alpha", "Beta"]);

			assert!(DryRun);

			assert!(Full);

			assert!(Release);
		},

		_ => panic!("expected Documentation verb"),
	}
}
