//! # Test::Performance::Metrics::Emit::Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline: verification release emit clears stale prune snapshots and preserves the pipeline row.

/// Verification release emit clears stale prune snapshots and preserves the pipeline row.
#[test]
fn Emit_Verification_Release_Clears_Stale_Prune_And_Preserves_Pipeline() {
	use LibraryMaintain::{
		Build::Pipeline,
		Performance::{Command, Metrics},
		Validate::{Incremental, Select},
	};

	let _Serial = TestSupport::Serial::Fn();

	Incremental::Reset_Prune_State();

	let Root = Temporary("emit-release-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Root, true);

	let Has_Prune =
		|Report: &Metrics::Report::Row::Struct, Kind: &str| -> bool {
			let Jsonl = Metrics::Render::JSONL::Fn(Report);

			let Text = Command::Report_Text(Report);

			let Kind_Field = format!("\"kind\":\"{Kind}\"");

			let Text_Line = format!("  {Kind}: ");

			assert_eq!(
				Jsonl.contains(&Kind_Field),
				Text.contains(&Text_Line),
				"{Kind} JSONL/text parity"
			);

			Jsonl.contains(&Kind_Field)
		};

	let Stale = Incremental::Prune_Except(
		&Root,
		&[],
		None,
		Incremental::Maximum_Entries,
	);

	assert!(Incremental::Last_Prune().is_some());

	let mut Closure =
		LibraryMaintain::Validate::Impact::Closure::Empty(Select::Mode::Full);

	Closure.Stages.push(Pipeline::Stage::Enum::Gate.ID().to_string());

	let Shard =
		serde_json::json!({"root": "abc", "shards": [{"name": "Upstream"}]});

	let Certificate = serde_json::json!({"generators": 2});

	let Pipeline_Report = Pipeline::Report::Struct {
		Selection: Some(Pipeline::Selection::Enum::Regenerate),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	Metrics::Emit::Pipeline::Fn(&Root, &Pipeline_Report)
		.expect("emit pipeline");

	let Stored = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Stored.Verification_Prune.is_none());

	let Stored_Row = Stored.Pipeline.as_ref().expect("stored pipeline row");

	assert_eq!(Stored_Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Stored_Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	let Release = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct::default().With_Release(true)),
		None,
	)
	.expect("emit release verification");

	assert!(
		Release.Verification_Prune.is_none(),
		"release/bypass metrics must not carry a stale process-wide Last_Prune"
	);

	let Row = Release.Pipeline.as_ref().expect("pipeline row preserved");

	assert!(Row.Verification_Prune.is_none());

	assert!(Row.Impact.is_some());

	assert_eq!(Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	assert!(Release.Package_Prune.is_none());

	assert!(!Has_Prune(&Release, "verification-prune"));

	assert!(!Has_Prune(&Release, "package-prune"));

	assert!(!Has_Prune(&Release, "pipeline-verification-prune"));

	assert!(
		Incremental::Last_Prune().is_some(),
		"emitter must not clear the process-wide snapshot"
	);

	let Selected = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct::default()),
		None,
	)
	.expect("emit selected verification");

	assert_eq!(
		Selected.Verification_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Stale.Scanned)
	);

	assert!(
		Selected
			.Pipeline
			.as_ref()
			.expect("selected pipeline row")
			.Verification_Prune
			.is_none()
	);

	assert!(Has_Prune(&Selected, "verification-prune"));

	assert!(!Has_Prune(&Selected, "package-prune"));

	assert!(!Has_Prune(&Selected, "pipeline-verification-prune"));

	let Full_Plan = Metrics::Emit::Verification::Fn(
		&Root,
		None,
		Some(Metrics::Selection::Test::Struct {
			Full: true,
			..Default::default()
		}),
		None,
	)
	.expect("emit full-plan verification");

	assert!(Full_Plan.Verification_Prune.is_none());

	assert!(Full_Plan.Package_Prune.is_none());

	assert!(Full_Plan.Pipeline.is_some());

	assert!(!Has_Prune(&Full_Plan, "verification-prune"));

	assert!(!Has_Prune(&Full_Plan, "package-prune"));

	assert!(!Has_Prune(&Full_Plan, "pipeline-verification-prune"));

	let Explicit =
		Metrics::Emit::Verification::With_Bypass(&Root, None, None, None, true)
			.expect("emit explicit bypass verification");

	assert!(Explicit.Verification_Prune.is_none());

	assert!(Explicit.Package_Prune.is_none());

	assert!(Explicit.Pipeline.is_some());

	assert!(!Has_Prune(&Explicit, "verification-prune"));

	assert!(!Has_Prune(&Explicit, "package-prune"));

	assert!(!Has_Prune(&Explicit, "pipeline-verification-prune"));

	let Process = Metrics::Emit::Process::With_Bypass(&Root, None, None, true)
		.expect("emit explicit bypass process");

	assert!(Process.Verification_Prune.is_none());

	assert!(Process.Package_Prune.is_none());

	assert!(Process.Pipeline.is_some());

	assert!(!Has_Prune(&Process, "verification-prune"));

	assert!(!Has_Prune(&Process, "package-prune"));

	assert!(!Has_Prune(&Process, "pipeline-verification-prune"));

	let Process_Normal =
		Metrics::Emit::Process::Fn(&Root, None, None).expect("emit process");

	assert_eq!(
		Process_Normal.Verification_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Stale.Scanned)
	);

	assert!(Has_Prune(&Process_Normal, "verification-prune"));

	assert!(!Has_Prune(&Process_Normal, "package-prune"));

	assert!(!Has_Prune(&Process_Normal, "pipeline-verification-prune"));

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Package_Stale = LibraryMaintain::Build::Package::Cache::Prune(
		&Root,
		None,
		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	assert_eq!(
		LibraryMaintain::Build::Package::Cache::Last_Prune()
			.as_ref()
			.map(|Each| Each.Scanned),
		Some(Package_Stale.Scanned)
	);

	let Bypass_Pipeline = Pipeline::Report::Struct {
		Selection: Some(Pipeline::Selection::Enum::Regenerate),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	Metrics::Emit::Pipeline::Fn(&Root, &Bypass_Pipeline)
		.expect("emit bypass pipeline");

	let Bypass_Metrics = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Bypass_Metrics.Verification_Prune.is_none());

	assert!(Bypass_Metrics.Package_Prune.is_none());

	let Bypass_Row =
		Bypass_Metrics.Pipeline.as_ref().expect("bypass pipeline row");

	assert!(Bypass_Row.Shard_Provenance.is_none());

	assert!(Bypass_Row.Certificate_Outcomes.is_none());

	assert!(!Has_Prune(&Bypass_Metrics, "verification-prune"));

	assert!(!Has_Prune(&Bypass_Metrics, "package-prune"));

	assert!(!Has_Prune(&Bypass_Metrics, "pipeline-verification-prune"));

	let Deferred_Pipeline =
		Pipeline::Report::Struct { Bypass: false, ..Bypass_Pipeline };

	Metrics::Emit::Pipeline::Fn(&Root, &Deferred_Pipeline)
		.expect("emit deferred pipeline");

	let Deferred_Metrics = Metrics::Store::Report::Read(&Root)
		.expect("read stored report")
		.expect("stored report");

	assert!(Deferred_Metrics.Verification_Prune.is_none());

	assert_eq!(
		Deferred_Metrics.Package_Prune.as_ref().map(|Each| Each.Scanned),
		Some(Package_Stale.Scanned)
	);

	let Deferred_Row =
		Deferred_Metrics.Pipeline.as_ref().expect("deferred pipeline row");

	assert!(Deferred_Row.Shard_Provenance.is_none());

	assert!(Deferred_Row.Certificate_Outcomes.is_none());

	assert!(!Has_Prune(&Deferred_Metrics, "verification-prune"));

	assert!(Has_Prune(&Deferred_Metrics, "package-prune"));

	assert!(!Has_Prune(&Deferred_Metrics, "pipeline-verification-prune"));

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
