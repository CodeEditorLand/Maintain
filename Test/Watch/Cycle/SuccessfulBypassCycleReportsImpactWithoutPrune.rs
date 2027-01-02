//! # Test::Watch::Cycle::SuccessfulBypassCycleReportsImpactWithoutPrune: a successful bypass cycle reports impact without prune.

/// A successful bypass cycle reports impact without prune.
#[test]
fn SuccessfulBypassCycleReportsImpactWithoutPrune() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("successful-bypass-cycle");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let mut Plan = Gate_Plan(&Root);

	Plan.Stages.clear();

	Plan.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Unchanged;

	Plan.Verification.Validators.clear();

	Plan.Verification.Gates.clear();

	Plan.Verification.Scenarios.clear();

	Plan.Tests = LibraryMaintain::Test::Impact::Plan {
		Mode: LibraryMaintain::Test::Impact::Mode::Full,

		Changed: Plan.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	Plan.Full_Fallback = true;

	Plan.Changed = vec![String::from("Element/Common/Source/Other.ts")];

	assert!(!Plan.Is_Unchanged());

	assert!(Plan.Bypasses_Cache());

	let Report = LibraryMaintain::Build::Watch::Run::Fn(&Temp, &Plan, false)
		.expect("successful bypass cycle");

	assert!(Report.Passed);

	assert!(!Report.Dry_Run);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Impact.is_some());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Shard_Provenance.is_some());

	assert!(Report.Certificate_Outcomes.is_some());

	let Json = Report.To_JSON();

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert!(Json["verification_prune"].is_null());

	assert!(Json["shard_provenance"].is_object());

	assert!(Json["certificate_outcomes"].is_object());

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Line| serde_json::from_str(Line).expect("watch jsonl line"))
		.collect();

	assert_eq!(Lines.len(), 4);

	assert_eq!(
		Lines.iter().filter(|Each| Each["kind"] == "shard-provenance").count(),
		1
	);

	assert_eq!(
		Lines
			.iter()
			.filter(|Each| Each["kind"] == "certificate-outcomes")
			.count(),
		1
	);

	assert_eq!(Lines.iter().filter(|Each| Each["kind"] == "impact").count(), 1);

	assert!(Lines.iter().any(|Each| {
		Each["kind"] == "watch"
			&& Each["impact"]["schema"] == "Land.ImpactClosure/1"
			&& Each["verification_prune"].is_null()
			&& Each["shard_provenance"].is_object()
			&& Each["certificate_outcomes"].is_object()
	}));

	let Stored =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(&Temp)
			.expect("read metrics")
			.expect("stored bypass metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(Stored.Package_Prune.is_none());

	assert!(Stored.Pipeline.is_none());

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
use crate::Support::Temp_Root::Fn as Temp_Root;
