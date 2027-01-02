//! # Test::Validate::Incremental::Outcome::incremental_outcomes_report_cache_why_and_jsonl_rows: Incremental outcomes report cache why and JSONL rows.

/// Incremental outcomes report cache why and JSONL rows.
#[test]
fn incremental_outcomes_report_cache_why_and_jsonl_rows() {

	let Fixture = Scratch("outcomes-report");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"ReportedCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"ReportedCheck",
	));

	let Rows = Incremental::Outcomes(&Fixture);

	assert_eq!(Rows.len(), 1);

	let Row = &Rows[0];

	assert_eq!(Row.Stage, Incremental::Stage_Gate);

	assert_eq!(Row.Name, "ReportedCheck");

	assert_eq!(Row.Namespace, Incremental::Namespace_Gate);

	assert_eq!(Row.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Row.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(Row.Passed);

	let Json = Row.To_JSON();

	for Key in [
		"stage",

		"name",

		"namespace",

		"cache",

		"why",

		"passed",

		"generator",

		"input_digest",

		"configuration_digest",

		"output_digest",
	] {
		assert!(Json.get(Key).is_some(), "missing JSON key {Key}");
	}

	assert_eq!(Json["cache"], "hit");

	assert_eq!(Json["why"], "current");

	let Report = Incremental::Outcomes_JSON(&Fixture);

	assert_eq!(Report["count"], 1);

	assert_eq!(Report["outcomes"][0]["name"], "ReportedCheck");

	let Jsonl = Incremental::Outcomes_JSONL(&Fixture);

	assert_eq!(Jsonl.lines().count(), 1);

	let Parsed:serde_json::Value =
		serde_json::from_str(Jsonl.lines().next().unwrap()).expect("jsonl row");

	assert_eq!(Parsed["stage"], Incremental::Stage_Gate);

	let Savings = Incremental::Cache_Savings(&Fixture);

	assert_eq!(Savings["total"], 1);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["passed"], 1);

	assert_eq!(Savings["by_stage"][0]["stage"], Incremental::Stage_Gate);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::Report;
use LibraryMaintain::Validate::Incremental;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Incremental::Cache_Inputs::Const as CACHE_INPUTS;
use crate::Support::Incremental::Cache_Configuration::Const as CACHE_CONFIG;
