//! # Test::Validate::Validator::Behavior::environment_registry_flags_new_raw_reads: Environment registry flags new raw reads.

/// Environment registry flags new raw reads.
#[test]
fn environment_registry_flags_new_raw_reads() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-stale");

	Write_Fixture(
		&Fixture,

		"Element/NewArea/Source/Sample.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"LAND_NEW\").ok()\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	// Generated accessor freshness is owned by CodegenCheck; the validator
	// must not carry a second freshness check.
	assert!(
		Outcome.Results.iter().all(|Each| {
			Each.Check != "generated-rust-fresh"
				&& Each.Check != "generated-typescript-fresh"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-raw-environment-reads")

				&& Each.contains("Element/NewArea/Source/Sample.rs:2")

				&& Each.contains("env::var(")
		}),

		"{Errors:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
