//! # Test::Export::Cases::run_folds_the_first_two_steps_to_ran: Assert the first two export steps run in plan order with digests, commands and gates.

/// Assert the first two export steps run in plan order with digests,
/// commands and gates.
#[test]
fn Run_Folds_The_First_Two_Steps_To_Ran() {

	let Plan:Vec<Store::Workflow::Step::Type> =
		crate::Support::Planned::Fn().into_iter().take(2).collect();

	assert_eq!(
		Plan.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),

		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],

		"the plan holds the first two steps"
	);

	let (Steps, Result) = Run(&Plan, &crate::Support::Context::Fn());

	assert!(Result.is_ok(), "both pure steps run: {Result:?}");

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),

		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],

		"the fold keeps the plan order"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(
		Resolve.Digest,

		Projective::File::Digest_Of::Fn(
			"Desktop|CommandRelay,Window,DocumentService|"
		),

		"resolve digests the constraint row"
	);

	assert_eq!(Resolve.Digest.len(), 64);

	assert!(
		Resolve.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),

		"resolve digest `{}` is hex",

		Resolve.Digest
	);

	assert_eq!(Resolve.Command, "Constraint::From");

	assert_eq!(Resolve.Gate, "cargo test -p Store --test Constraint");

	let Derive = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/derive")
		.expect("the derive step survives");

	assert_eq!(Derive.Outcome, "Ran");

	assert_eq!(
		Derive.Digest,

		Projective::File::Digest_Of::Fn("Desktop+Sky|Desktop"),

		"derive digests the selection row"
	);

	assert_eq!(Derive.Digest.len(), 64);

	assert!(
		Derive.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),

		"derive digest `{}` is hex",

		Derive.Digest
	);

	assert_eq!(Derive.Command, "Selection::Derive");

	assert_eq!(Derive.Gate, "cargo test -p Store --test Selection");
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Run::Fn as Run;
