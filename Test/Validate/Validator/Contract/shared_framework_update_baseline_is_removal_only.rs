//! # Test::Validate::Validator::Contract::shared_framework_update_baseline_is_removal_only: Shared framework update baseline is removal only.

/// Shared framework update baseline is removal only.
#[test]
fn shared_framework_update_baseline_is_removal_only() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework-removal-only");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(&Fixture, Baseline_Relative, &Shared_Framework_Baseline(&[]));

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Growth.rs",

		"pub fn Growth() {\n\tlet _ = reqwest::Client::new();\n\tstd::fs::write(\"a\", \"b\").unwrap();\n}\n",
	);

	let Growth = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	let Growth_Errors:Vec<String> = Growth
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Growth_Errors.iter().any(|Each| {
			Each.contains("ratchet reqwest_client_new grew")

				&& Each.contains(
					"removal-only baseline refuses to raise an allowance",
				)
		}),

		"{Growth_Errors:?}"
	);

	assert!(
		Growth_Errors.iter().any(|Each| Each.contains("baseline not updated")),

		"{Growth_Errors:?}"
	);

	let Unchanged:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert_eq!(Unchanged["Rules"]["reqwest_client_new"].as_u64(), Some(0));

	assert_eq!(Unchanged["Rules"]["direct_fs_write"].as_u64(), Some(0));

	// A reduction is accepted and locked in; existing allowances never rise.
	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		&Shared_Framework_Baseline(&[
			("reqwest_client_new", 2),

			("direct_fs_write", 1),
		]),
	);

	let Reduced = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Reduced.Counts().Error, 0, "{:?}", Reduced.Results);

	let Locked:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert_eq!(Locked["Rules"]["reqwest_client_new"].as_u64(), Some(1));

	assert_eq!(Locked["Rules"]["direct_fs_write"].as_u64(), Some(1));

	// A rule with no measured baseline entry is refused instead of added.
	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		&serde_json::to_string(&serde_json::json!({
			"Policy": "removal-only",
			"Rules": { "reqwest_client_new": 1 },
			"Schema": 1
		}))
		.expect("baseline json"),
	);

	let Missing = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	let Missing_Errors:Vec<String> = Missing
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Missing_Errors.iter().any(|Each| {
			Each.contains("ratchet direct_fs_write is not in the baseline")
		}),

		"{Missing_Errors:?}"
	);

	assert!(
		Missing_Errors.iter().any(|Each| Each.contains("baseline not updated")),

		"{Missing_Errors:?}"
	);

	let Not_Added:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert!(Not_Added["Rules"].get("direct_fs_write").is_none());

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Fixture::Shared_Framework_Baseline::Fn as Shared_Framework_Baseline;
