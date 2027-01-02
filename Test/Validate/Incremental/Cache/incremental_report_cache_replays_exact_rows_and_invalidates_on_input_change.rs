//! # Test::Validate::Incremental::Cache::incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change: Incremental report cache replays exact rows and invalidates on input change.

/// Incremental report cache replays exact rows and invalidates on input change.
#[test]
fn incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change()

{

	let Fixture = Scratch("incremental-cache-report");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Validate,

		"sample-validator",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Report = Report::Report {
		Name:String::from("sample-validator"),

		Results:vec![
			Report::Result {
				Check:String::from("sample"),

				Detail:String::from("ok"),

				Level:Report::Level::Pass,
			},

			Report::Result {
				Check:String::from("note"),

				Detail:String::from("info"),

				Level:Report::Level::Info,
			},
		],
	};

	let Probe = Incremental::Probe_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(!Probe.Is_Hit());

	assert!(Incremental::Record_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",

		&Report,
	));

	let Hit = Incremental::Probe_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(Hit.Is_Hit());

	let Replayed =
		Incremental::Read_Report(&Fixture, &Hit).expect("report replay");

	assert_eq!(Replayed, Report);

	assert_eq!(
		Incremental::Decode_Report(&Incremental::Encode_Report(&Report)),

		Some(Report.clone())
	);

	Write_Fixture(&Fixture, "Source/Input.txt", "two\n");

	let Changed = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Validate,

		"sample-validator",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Miss = Incremental::Probe_Report(
		&Fixture,

		&Changed,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(!Miss.Is_Hit());

	assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::Report;
use LibraryMaintain::Validate::{
	Check,
	Incremental,
};

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Incremental::Cache_Inputs::Const as CACHE_INPUTS;
use crate::Support::Incremental::Cache_Configuration::Const as CACHE_CONFIG;
