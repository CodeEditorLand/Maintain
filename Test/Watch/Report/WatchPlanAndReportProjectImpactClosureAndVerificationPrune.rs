//! # Test::Watch::Report::WatchPlanAndReportProjectImpactClosureAndVerificationPrune: watch plan and report project impact closure and verification prune.

/// Watch plan and report project impact closure and verification prune.
#[test]
fn WatchPlanAndReportProjectImpactClosureAndVerificationPrune() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Impact = Plan.Impact_Closure();

	let Json = Plan.To_JSON();

	assert_eq!(Json, Plan.To_JSON());

	assert_eq!(Json["schema"], "Land.WatchPlan/1");

	assert_eq!(Json["impact"], Impact.To_JSON());

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(
		Json["reasons"].as_array().map(Vec::len),
		Some(Impact.Reasons.len())
	);

	assert_eq!(Json["reasons"], Impact.To_JSON()["reasons"]);

	for Key in [
		"artifacts",
		"closure_shards",
		"cross_owner",
		"cross_shard",
		"fact_families",
		"impact_owners",
		"producers",
		"reasons",
	] {
		assert!(Json.get(Key).is_some(), "flat plan key {Key} missing");
	}

	assert_eq!(
		Json["impact_owners"].as_array().map(|Each| Each.len()),
		Some(Impact.Owners.len())
	);

	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned: 5,

		Kept: 3,

		Pruned: 2,

		Corrupt: 1,

		Failed: 0,

		Reclaimed_Bytes: 1024,

		Invalidated: 1,

		..Default::default()
	};

	let Pipeline = LibraryMaintain::Build::Pipeline::Report::Struct {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Enum::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune.clone()),

		Impact: Some(Impact.clone()),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Report = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: false,

		Stages: 0,

		Pipeline: Some(Pipeline),

		Verification: vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
			Name: String::from("gate"),

			Passed: true,

			Detail: String::from("ok"),
		}],

		Tests: LibraryMaintain::Test::Impact::Summary {
			Selected: 2,

			Passed: 2,

			Cached: 1,

			Failed: 0,
		},

		Passed: true,

		Verification_Prune: Some(Prune.clone()),

		Impact: Some(Impact.clone()),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Json = Report.To_JSON();

	assert_eq!(Json, Report.To_JSON());

	assert_eq!(Json["schema"], "Land.WatchReport/1");

	assert_eq!(Json["passed"], true);

	assert_eq!(Json["dry_run"], false);

	assert_eq!(Json["impact"], Impact.To_JSON());

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert!(Json["shard_provenance"].is_null());

	assert!(Json["certificate_outcomes"].is_null());

	assert_eq!(Json["stages"], 0);

	assert_eq!(Json["verification"][0]["name"], "gate");

	assert_eq!(Json["verification"][0]["passed"], true);

	assert_eq!(Json["tests"]["selected"], 2);

	assert_eq!(Json["tests"]["passed"], 2);

	assert_eq!(Json["tests"]["cached"], 1);

	assert_eq!(Json["tests"]["failed"], 0);

	assert_eq!(Json["pipeline"]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Json["pipeline"]["verification_prune"]["pruned"], 2);

	assert_eq!(Json["verification_prune"]["pruned"], 2);

	assert_eq!(Json["verification_prune"]["invalidated"], 1);

	assert_eq!(
		Json["verification_prune"]["schema"],
		"Land.VerificationCachePrune/1"
	);

	let Lines = Report.To_JSONL();

	assert_eq!(Lines, Report.To_JSONL());

	let Rows: Vec<serde_json::Value> = Lines
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Rows.len(), 3);

	assert_eq!(Rows[0]["kind"], "watch");

	assert_eq!(Rows[0]["schema"], "Land.WatchReport/1");

	assert_eq!(Rows[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Rows[0]["tests"]["selected"], 2);

	assert_eq!(Rows[0]["pipeline"]["verification_prune"]["pruned"], 2);

	assert_eq!(Rows[0]["verification_prune"]["pruned"], 2);

	assert!(Rows[0]["shard_provenance"].is_null());

	assert!(Rows[0]["certificate_outcomes"].is_null());

	assert_eq!(Rows[1]["kind"], "impact");

	assert_eq!(Rows[1]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Rows[2]["kind"], "watch-verification");

	assert_eq!(Rows[2]["name"], "gate");

	assert_eq!(Rows[2]["passed"], true);

	let Dry = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: true,

		Stages: 3,

		Pipeline: None,

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Dry_Json = Dry.To_JSON();

	assert_eq!(Dry_Json["schema"], "Land.WatchReport/1");

	assert!(Dry_Json["pipeline"].is_null());

	assert!(Dry_Json["verification_prune"].is_null());

	assert!(Dry_Json["impact"].is_null());

	assert!(Dry_Json["shard_provenance"].is_null());

	assert!(Dry_Json["certificate_outcomes"].is_null());

	let Dry_Lines = Dry.To_JSONL();

	assert_eq!(Dry_Lines.lines().count(), 1);

	assert!(Dry_Lines.contains("\"kind\":\"watch\""));

	assert!(!Dry_Lines.contains("watch-verification"));

	assert!(!Dry_Lines.contains("verification-prune"));

	assert!(!Dry_Lines.contains("\"kind\":\"impact\""));

	Report.Print(true);

	Dry.Print(true);
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
