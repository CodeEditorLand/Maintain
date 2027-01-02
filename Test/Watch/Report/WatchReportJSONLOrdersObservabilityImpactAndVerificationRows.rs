//! # Test::Watch::Report::WatchReportJSONLOrdersObservabilityImpactAndVerificationRows: watch report JSONL orders observability, impact and verification rows.

/// Watch report JSONL orders observability, impact and verification rows.
#[test]
fn WatchReportJSONLOrdersObservabilityImpactAndVerificationRows() {
	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned: 1,

		Kept: 1,

		..Default::default()
	};

	let Impact = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Selected,
	);

	let Shard = serde_json::json!({
		"certificate_cache": serde_json::Value::Null,

		"certificate_outcomes": [],

		"root_all": "",

		"shard_outcomes": [],

		"shards": [],
	});

	let Certificate = serde_json::json!({
		"collector": serde_json::Value::Null,

		"outcomes": [],
	});

	let Report = LibraryMaintain::Build::Watch::Report::Struct {
		Dry_Run: false,

		Stages: 0,

		Pipeline: None,

		Verification: vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
			Name: String::from("gate"),

			Passed: true,

			Detail: String::from("ok"),
		}],

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: Some(Prune),

		Impact: Some(Impact),

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Json = Report.To_JSON();

	assert_eq!(Json["schema"], "Land.WatchReport/1");

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(
		Json["verification_prune"]["schema"],
		"Land.VerificationCachePrune/1"
	);

	assert!(Json["shard_provenance"].is_object());

	assert!(Json["certificate_outcomes"].is_object());

	let Rows: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Rows.len(), 5);

	assert_eq!(Rows[0]["kind"], "watch");

	assert_eq!(Rows[0]["schema"], "Land.WatchReport/1");

	assert_eq!(Rows[1]["kind"], "shard-provenance");

	assert_eq!(Rows[2]["kind"], "certificate-outcomes");

	assert_eq!(Rows[3]["kind"], "impact");

	assert_eq!(Rows[3]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Rows[4]["kind"], "watch-verification");

	assert_eq!(Rows[4]["name"], "gate");

	Report.Print(true);

	Report.Print(false);

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	Plan.Print(true);

	Plan.Print(false);
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
