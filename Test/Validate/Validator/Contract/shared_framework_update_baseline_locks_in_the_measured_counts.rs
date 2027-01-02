//! # Test::Validate::Validator::Contract::shared_framework_update_baseline_locks_in_the_measured_counts: Shared framework update baseline locks in the measured counts.

/// Shared framework update baseline locks in the measured counts.
#[test]
fn shared_framework_update_baseline_locks_in_the_measured_counts() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework-update");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	let Updated = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Updated.Counts().Error, 0, "{:?}", Updated.Results);

	assert!(
		Updated.Results.iter().any(|Each| {
			Each.Level == Report::Level::Info
				&& Each.Check == "baseline updated"
				&& Each.Detail == Baseline_Relative
		}),

		"{:?}",

		Updated.Results
	);

	let Baseline:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline written"),
	)
	.expect("baseline json");

	assert_eq!(Baseline["Rules"]["reqwest_client_new"].as_u64(), Some(1));

	let Checked = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Checked.Counts().Error, 0, "{:?}", Checked.Results);

	assert!(
		Checked.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "ratchet reqwest_client_new unchanged (1)"
		}),

		"{:?}",

		Checked.Results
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
