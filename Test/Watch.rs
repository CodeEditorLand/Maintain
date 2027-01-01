//! # Watch: filesystem-change-driven incremental loop mapping and invalidation
//!
//! ## Contract
//!
//! - `Build::Watch::Normalize`/`Skipped`/`Batch` normalize absolute, relative
//!   and backslash paths to root-relative slash paths, drop outside, traversal,
//!   `.git`, generated, Knowledge store and default ignored paths, and
//!   deduplicate/sort the remaining batch.
//! - `Build::Watch::Map` maps changed files to affected stages through
//!   `Build::Pipeline::Affected`, to verification checks and knowledge shards
//!   through `Validate::Select::Build_With_Changed`, and to test suites through
//!   `Test::Impact::Build`; an unmapped file falls back to every semantic stage
//!   and the full verification matrix; an empty batch is unchanged.
//! - `Build::Watch::Run_With` runs only the planned stages in DAG order under
//!   the single-builder lock, then the selected verification and test
//!   executors; a busy lock refuses before any executor runs; a dry run invokes
//!   no executor.
//! - `Build::Watch::Loop` wraps `Hosted::Watch::Session`: ignored paths are
//!   refused, a stale timer generation is `Stale`, `Flush` maps and runs the
//!   pending events, and `Dispose` closes the scope.
//! - `MUST` map read-only against the checkout root and use temporary
//!   directories only for lock tests; no stage body, validator or test suite
//!   runs.
//!
//! ## Limits
//!
//! - Mapping is declaration-level; the real stage, gate, validator and test
//!   bodies are exercised by the deferred verification phase.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

fn Repo_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn Temp_Root(Name: &str) -> PathBuf {
	let Base = TestSupport::Scratch::Dir::Fn(
		"land-watch-integration",
		&format!("{Name}-{}", Hosted::Time::Now_Nanos::Fn()),
	);

	std::fs::create_dir_all(Base.join("Target")).expect("temp target");

	Base
}

fn Gate_Plan(Root: &Path) -> LibraryMaintain::Build::Watch::Plan {
	Map(
		Root,
		&Batch::From_Paths(
			Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("gate plan")
}

#[test]
fn NormalizeAndBatchFilterIgnoredAndGeneratedPaths() {
	let Root = Path::new("D:/Land");

	assert_eq!(
		Normalize(Root, Path::new("D:\\Land\\Element\\A.rs")),
		Some(String::from("Element/A.rs"))
	);

	assert_eq!(Normalize(Root, Path::new("D:/Other/A.rs")), None);

	assert_eq!(Normalize(Root, Path::new("Element/../A.rs")), None);

	assert!(Skipped("Target/Knowledge.redb"));

	assert!(Skipped("Element/Common/TypeScript/Generated/Table.ts"));

	assert!(Skipped(".git/HEAD"));

	let Batch = Batch::From_Paths(
		Root,
		&[
			String::from("Element/B.rs"),
			String::from("Element/B.rs"),
			String::from("Element/A.rs"),
			String::from("Target/Knowledge.redb"),
		],
	);

	assert_eq!(
		Batch.Paths,

		vec![String::from("Element/A.rs"), String::from("Element/B.rs")]
	);

	assert_eq!(Batch.Offered, 4);

	assert_eq!(Batch.Dropped, 1);
}

#[test]
fn ChangedFilesMapToOnlyAffectedStagesShardsAndChecks() {

	let Root = Repo_Root();

	let Unchanged = Map(&Root, &Batch::default()).expect("unchanged plan");

	assert!(Unchanged.Is_Unchanged());

	assert!(Unchanged.Stages.is_empty());

	assert!(Unchanged.Shard_Names().is_empty());

	let Order_Plan = Map(
		&Root,

		&Batch::From_Paths(
			&Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Build/Order.rs",
			)],
		),
	)
	.expect("order plan");

	assert!(!Order_Plan.Full_Fallback);

	assert_eq!(
		Order_Plan.Verification.Mode,

		LibraryMaintain::Validate::Select::Mode::Selected
	);

	let Order_IDs = Order_Plan.Stage_IDs();

	assert!(Order_IDs.iter().any(|Each| Each == "order-check"));

	assert!(Order_IDs.iter().any(|Each| Each == "gate"));

	assert!(!Order_IDs.iter().any(|Each| Each == "rest-inspect-fact"));

	let Gate_Plan = Gate_Plan(&Root);

	assert_eq!(
		Gate_Plan.Stage_IDs(),

		vec![
			String::from("gate"),

			String::from("implementation"),

			String::from("manual"),
		]
	);

	assert_eq!(
		Gate_Plan.Stage_Keys(),

		vec![
			String::from("gate"),

			String::from("implementation"),

			String::from("manual"),
		]
	);

	let Changed_Store = String::from("Substrate/Store/Source/Derived.rs");

	let Store_Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[Changed_Store.clone()]))
			.expect("store plan");

	assert_eq!(
		Store_Plan.Shard_Names(),

		LibraryMaintain::Validate::Shard::Of_Path(&Changed_Store)
	);

	let Fallback = Map(
		&Root,

		&Batch::From_Paths(&Root, &[String::from("Unknown/Changed.txt")]),
	)
	.expect("fallback plan");

	assert!(Fallback.Full_Fallback);

	assert_eq!(
		Fallback.Stages.len(),

		LibraryMaintain::Build::Pipeline::Stage::All().len()
	);

	let Selector = LibraryMaintain::Build::Watch::Batch {
		Paths: vec![String::from("Target/Knowledge.redb#Contract.Service")],

		Offered: 1,

		Dropped: 0,
	};

	let Fact_Plan = Map(&Root, &Selector).expect("fact family plan");

	assert!(Fact_Plan.Fact_Families.iter().any(|Each| Each == "Service"));

	assert!(!Fact_Plan.Shard_Names().is_empty());

	assert_eq!(
		Fallback.Verification.Mode,

		LibraryMaintain::Validate::Select::Mode::Full_Fallback
	);
}

#[test]
fn PlanBypassesCacheForFullFallbackAndFullSelection() {

	let Root = Repo_Root();

	let Selected = Gate_Plan(&Root);

	assert!(!Selected.Full_Fallback);

	assert!(!Selected.Bypasses_Cache());

	assert_eq!(Selected.To_JSON()["bypass_cache"], false);

	for ID in Selected.Stage_IDs() {
		assert!(
			LibraryMaintain::Build::Pipeline::Stage::From_ID(&ID).is_some(),

			"watch stage {ID} must resolve through Build::Pipeline::Stage"
		);
	}

	let Fallback = Map(
		&Root,

		&Batch::From_Paths(&Root, &[String::from("Unknown/Changed.txt")]),
	)
	.expect("fallback plan");

	assert!(Fallback.Full_Fallback);

	assert!(Fallback.Bypasses_Cache());

	assert_eq!(Fallback.To_JSON()["bypass_cache"], true);

	let mut Full = Selected.clone();

	Full.Full_Fallback = false;

	Full.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Full;

	assert!(Full.Bypasses_Cache());

	assert_eq!(Full.To_JSON()["bypass_cache"], true);

	let mut Full_Fallback = Selected.clone();

	Full_Fallback.Full_Fallback = false;

	Full_Fallback.Verification.Mode =
		LibraryMaintain::Validate::Select::Mode::Full_Fallback;

	assert!(Full_Fallback.Bypasses_Cache());
}

#[test]
fn RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing() {

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Called = Cell::new(false);

	let Dry = Run_With(
		&Root,

		&Plan,

		true,

		|_| {
			Called.set(true);

			Ok(None)
		},

		|_| {
			Called.set(true);

			Vec::new()
		},

		|_| {
			Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	)
	.expect("dry run");

	assert!(!Called.get());

	assert!(Dry.Dry_Run);

	assert_eq!(Dry.Stages, 3);

	let Temp = Temp_Root("run");

	let mut Ran_Stages: Vec<Vec<String>> = Vec::new();

	let Report = Run_With(
		&Temp,

		&Plan,

		false,

		|Stages| {
			Ran_Stages.push(
				Stages.iter().map(|Each| Each.ID().to_string()).collect(),
			);

			Ok(None)
		},

		|_| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("gate"),

				Passed: true,

				Detail: String::from("ok"),
			}]
		},

		|Tests| {
			Ok(LibraryMaintain::Test::Impact::Summary {
				Selected: Tests.Suites.len(),

				Passed: Tests.Suites.len(),

				Cached: 0,

				Failed: 0,
			})
		},
	)
	.expect("run");

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(Report.Passed);

	assert_eq!(
		Ran_Stages[0],

		vec![
			String::from("gate"),

			String::from("implementation"),

			String::from("manual"),
		]
	);

	let Busy_Temp = Temp_Root("busy");

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Busy_Temp)
		.expect("hold temp lock");

	let Called = Cell::new(false);

	let Refused = Run_With(
		&Busy_Temp,

		&Plan,

		false,

		|_| {
			Called.set(true);

			Ok(None)
		},

		|_| {
			Called.set(true);

			Vec::new()
		},

		|_| {
			Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	);

	drop(Held);

	let _ = std::fs::remove_dir_all(&Busy_Temp);

	assert!(Refused.is_err());

	assert!(!Called.get());
}

#[test]
fn LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan() {

	let Root = Repo_Root();

	let mut Watch_Loop = Loop::New(&Root, Loop::Default_Options(), true);

	assert!(matches!(Watch_Loop.Pump(999), Pump_Outcome::Stale));

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path: Root.join("Target").join("Knowledge.redb"),
			Kind: Hosted::Watch::Kind::Modify,
		}),

		Hosted::Watch::Submit_Outcome::Ignored
	);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),
			Kind: Hosted::Watch::Kind::Modify,
		}),

		Hosted::Watch::Submit_Outcome::Accepted
	);

	let Report = Watch_Loop.Flush().expect("flush dry run");

	assert!(Report.Dry_Run);

	assert_eq!(Report.Stages, 3);

	let _ = Watch_Loop.Dispose();

	assert!(Watch_Loop.Is_Closed());
}

#[test]
fn UnchangedCycleSkipsImpactPersistAndVerificationPrune() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("unchanged-cycle");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[])).expect("unchanged plan");

	assert!(Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan(&Temp, &Plan, false),

		0
	);

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan(&Temp, &Plan, false)
			.is_none()
	);

	let Report = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false)
		.expect("unchanged run");

	assert!(Report.Passed);

	assert!(!Report.Dry_Run);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(
		!Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Entries = Hosted::Stage::Cache::Manager_Of(&Temp).Entries();

	assert!(!Entries.iter().any(|Each| Each.Namespace == "maintain-impact"));

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn WatchPruneLeavesOwnedNamespacesToTheirOwnPasses() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("prune-owned");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Temp);

	for (Namespace, Name) in [
		("maintain-gate", "Corrupt_Gate"),

		("maintain-typescript-validity", "Corrupt_TypeScript"),

		("maintain-validate", "Corrupt_Validate"),

		("maintain-validate-certificate", "Corrupt_Certificate"),

		("maintain-test", "Corrupt_Test"),
	] {
		let Key = Hosted::Cache::Key::Key::Of(
			Namespace,

			Name,

			"producer-corrupt",

			"source-corrupt",
		)
		.expect("corrupt key");

		assert!(
			Manager
				.Write(&Key, &serde_json::json!({"Schema":"corrupt"}))
				.is_ok()
		);
	}

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache(&Temp);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
			&& Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(
		Report.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	let Remaining = Manager.Entries();

	for (Namespace, Name) in [
		("maintain-gate", "Corrupt_Gate"),

		("maintain-typescript-validity", "Corrupt_TypeScript"),

		("maintain-validate", "Corrupt_Validate"),

		("maintain-validate-certificate", "Corrupt_Certificate"),
	] {
		assert!(
			Remaining.iter().any(|Each| {
				Each.Namespace == Namespace && Each.Name == Name
			})
		);
	}

	assert!(!Remaining.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Test"
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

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

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: Some(Prune.clone()),

		Impact: Some(Impact.clone()),

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Report = LibraryMaintain::Build::Watch::Report {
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

	let Dry = LibraryMaintain::Build::Watch::Report {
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

#[test]
fn WatchPruneRetiresStaleStageCheckpointsInOnePass() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("prune-retired-stage");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = &Temp;

	let Namespace = LibraryMaintain::Validate::Incremental::Namespace_For_Stage(
		"Maintain.Regenerate",
	);

	let Stale = "retired-stage-key";

	let Active = LibraryMaintain::Build::Pipeline::Stage::All()[0]
		.Checkpoint_Key()
		.to_string();

	let Stale_Identity =
		LibraryMaintain::Validate::Incremental::Identity_From_Digests(
			&Namespace,

			"Maintain.Regenerate",

			Stale,

			"input",

			"owner",

			"gen",

			"config",
		)
		.expect("stale identity");

	assert!(LibraryMaintain::Validate::Incremental::Record(
		Root,

		&Stale_Identity,

		"Maintain.Regenerate",

		Stale,
	));

	let Active_Identity =
		LibraryMaintain::Validate::Incremental::Identity_From_Digests(
			&Namespace,

			"Maintain.Regenerate",

			&Active,

			"input",

			"owner",

			"gen",

			"config",
		)
		.expect("active identity");

	assert!(LibraryMaintain::Validate::Incremental::Record(
		Root,

		&Active_Identity,

		"Maintain.Regenerate",

		&Active,
	));

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache(Root);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(!Entries.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Stale
	}));

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Active
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes() {

	let Shard = serde_json::json!({
		"certificate_cache": serde_json::Value::Null,

		"certificate_outcomes": [],

		"error": "unreadable",

		"root_all": "",

		"shard_outcomes": [],

		"shards": [],
	});

	let Certificate = serde_json::json!({
		"collector": serde_json::Value::Null,

		"outcomes": [],
	});

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	let Pipeline_Json = Pipeline.To_JSON();

	assert_eq!(Pipeline_Json["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Pipeline_Json["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),

		Some(0)
	);

	let Pipeline_Lines: Vec<serde_json::Value> = Pipeline
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Pipeline_Lines.len(), 3);

	assert_eq!(Pipeline_Lines[0]["kind"], "savings");

	assert_eq!(Pipeline_Lines[0]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Pipeline_Lines[0]["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),

		Some(0)
	);

	assert_eq!(Pipeline_Lines[1]["kind"], "shard-provenance");

	assert_eq!(Pipeline_Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(Pipeline_Lines[2]["kind"], "certificate-outcomes");

	assert_eq!(
		Pipeline_Lines[2]["certificate_outcomes"]["outcomes"]
			.as_array()
			.map(Vec::len),

		Some(0)
	);

	let Report = LibraryMaintain::Build::Watch::Report {
		Dry_Run: false,

		Stages: 0,

		Pipeline: Some(Pipeline),

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Json = Report.To_JSON();

	assert_eq!(Json["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Json["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	assert_eq!(Json["pipeline"]["shard_provenance"]["error"], "unreadable");

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 3);

	assert_eq!(Lines[0]["kind"], "watch");

	assert_eq!(Lines[0]["shard_provenance"]["error"], "unreadable");

	assert_eq!(
		Lines[0]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	assert_eq!(Lines[1]["kind"], "shard-provenance");

	assert_eq!(Lines[1]["shard_provenance"]["error"], "unreadable");

	assert_eq!(Lines[2]["kind"], "certificate-outcomes");

	assert_eq!(
		Lines[2]["certificate_outcomes"]["outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	let Dry = LibraryMaintain::Build::Watch::Report {
		Dry_Run: true,

		Stages: 0,

		Pipeline: None,

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	assert!(Dry.To_JSON()["shard_provenance"].is_null());

	assert!(Dry.To_JSON()["certificate_outcomes"].is_null());

	assert_eq!(Dry.To_JSONL().lines().count(), 1);

	Report.Print(true);

	Report.Print(false);

	Dry.Print(false);
}

#[test]
fn FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("failed-cycle-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let mut Plan = Gate_Plan(&Root);

	Plan.Tests = LibraryMaintain::Test::Impact::Plan {
		Mode: LibraryMaintain::Test::Impact::Mode::Selected,

		Changed: Plan.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert!(!Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	let _ = LibraryMaintain::Validate::Incremental::Prune_Except(
		&Temp,

		&[],

		None,

		LibraryMaintain::Validate::Incremental::Maximum_Entries,
	);

	let _ = LibraryMaintain::Build::Package::Cache::Prune(
		&Temp,

		None,

		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_some());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_some());

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Temp)
		.expect("hold temp lock");

	let Refused = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false);

	drop(Held);

	assert!(Refused.is_err());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_none());

	let Stored = LibraryMaintain::Performance::Metrics::Read_Report(&Temp)
		.expect("read metrics")
		.expect("stored failed metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(Stored.Package_Prune.is_none());

	let Repopulated =
		LibraryMaintain::Build::Watch::Prune_Plan(&Temp, &Plan, false)
			.expect("cached prune report");

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Last_Prune()
			.expect("repopulated prune snapshot"),

		Repopulated
	);

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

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

	let Report = LibraryMaintain::Build::Watch::Report {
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

#[test]
fn ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes() {

	let Root = Repo_Root();

	assert!(
		LibraryMaintain::Build::Watch::Scenario_Outcomes(&Root, &[], false)
			.is_empty()
	);

	let Outcomes = LibraryMaintain::Build::Watch::Scenario_Outcomes(
		&Root,

		&[String::from("unknown-watch-scenario")],

		true,
	);

	assert_eq!(Outcomes.len(), 1);

	assert_eq!(Outcomes[0].Name, "Scenario:unknown-watch-scenario");

	assert!(!Outcomes[0].Passed);

	assert!(Outcomes[0].Detail.contains("unknown scenario"));
}

#[test]
fn SuccessfulChangedCyclePopulatesImpactPruneAndSnapshots() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("successful-cycle");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let mut Plan = Gate_Plan(&Root);

	Plan.Stages.clear();

	Plan.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Unchanged;

	Plan.Verification.Validators.clear();

	Plan.Verification.Gates.clear();

	Plan.Verification.Scenarios.clear();

	Plan.Tests = LibraryMaintain::Test::Impact::Plan {
		Mode: LibraryMaintain::Test::Impact::Mode::Selected,

		Changed: Plan.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	Plan.Changed = vec![String::from("Element/Common/Source/Other.ts")];

	assert!(!Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	let Report = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false)
		.expect("successful changed cycle");

	assert!(Report.Passed);

	assert!(!Report.Dry_Run);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Impact.is_some());

	let Prune = Report.Verification_Prune.clone().expect("cycle prune report");

	assert_eq!(Prune.Failed, 0);

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Last_Prune()
			.expect("cycle prune snapshot"),

		Prune
	);

	let Stored = LibraryMaintain::Performance::Metrics::Read_Report(&Temp)
		.expect("read metrics")
		.expect("stored cycle metrics");

	assert_eq!(Stored.Verification_Prune.as_ref(), Some(&Prune));

	assert!(Stored.Package_Prune.is_none());

	assert!(Report.Shard_Provenance.is_some());

	assert!(Report.Certificate_Outcomes.is_some());

	let Json = Report.To_JSON();

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Json["verification_prune"]["failed"], 0);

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
			&& Each["verification_prune"]["failed"] == 0
			&& Each["shard_provenance"].is_object()

			&& Each["certificate_outcomes"].is_object()
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn BypassCycleRunClearsSnapshotsAndReportsNullPrune() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("bypass-cycle-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let mut Plan = Gate_Plan(&Root);

	Plan.Full_Fallback = true;

	Plan.Tests = LibraryMaintain::Test::Impact::Plan {
		Mode: LibraryMaintain::Test::Impact::Mode::Full,

		Changed: Plan.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert!(Plan.Bypasses_Cache());

	let _ = LibraryMaintain::Validate::Incremental::Prune_Except(
		&Temp,

		&[],

		None,

		LibraryMaintain::Validate::Incremental::Maximum_Entries,
	);

	let _ = LibraryMaintain::Build::Package::Cache::Prune(
		&Temp,

		None,

		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_some());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_some());

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Temp)
		.expect("hold temp lock");

	let Refused = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false);

	drop(Held);

	assert!(Refused.is_err());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(LibraryMaintain::Build::Package::Cache::Last_Prune().is_none());

	let Stored = LibraryMaintain::Performance::Metrics::Read_Report(&Temp)
		.expect("read metrics")
		.expect("stored bypass metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(Stored.Package_Prune.is_none());

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn DryRunCycleLeavesSnapshotsAndMetricsUntouched() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let Temp = Temp_Root("dry-cycle-prune");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	assert!(!Plan.Is_Unchanged());

	assert!(!Plan.Bypasses_Cache());

	let _ = LibraryMaintain::Validate::Incremental::Prune_Except(
		&Temp,

		&[],

		None,

		LibraryMaintain::Validate::Incremental::Maximum_Entries,
	);

	let _ = LibraryMaintain::Build::Package::Cache::Prune(
		&Temp,

		None,

		LibraryMaintain::Build::Package::Cache::Maximum_Entries,
	);

	let Seeded_Validate = LibraryMaintain::Validate::Incremental::Last_Prune()
		.expect("seeded validate prune");

	let Seeded_Package = LibraryMaintain::Build::Package::Cache::Last_Prune()
		.expect("seeded package prune");

	let Report = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, true)
		.expect("dry run");

	assert!(Report.Dry_Run);

	assert_eq!(Report.Stages, Plan.Stages.len());

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Last_Prune(),

		Some(Seeded_Validate)
	);

	assert_eq!(
		LibraryMaintain::Build::Package::Cache::Last_Prune(),

		Some(Seeded_Package)
	);

	assert!(
		LibraryMaintain::Performance::Metrics::Read_Report(&Temp)
			.expect("read metrics")
			.is_none()
	);

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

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

	let Report = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false)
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

	let Stored = LibraryMaintain::Performance::Metrics::Read_Report(&Temp)
		.expect("read metrics")
		.expect("stored bypass metrics");

	assert!(Stored.Verification_Prune.is_none());

	assert!(Stored.Package_Prune.is_none());

	assert!(Stored.Pipeline.is_none());

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Package::Cache::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed() {

	let Clock = std::sync::Arc::new(Hosted::Time::Manual_Clock::New(0));

	let Root = Repo_Root();

	let mut Watch_Loop =
		Loop::With_Clock(&Root, Loop::Default_Options(), Clock.clone(), true);

	assert_eq!(Watch_Loop.Root(), Root.as_path());

	assert!(Watch_Loop.Arm_After().is_none());

	assert_eq!(Watch_Loop.Pending(), 0);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path: Root.join("Target").join("Knowledge.redb"),

			Kind: Hosted::Watch::Kind::Modify,
		}),

		Hosted::Watch::Submit_Outcome::Ignored
	);

	assert_eq!(Watch_Loop.Pending(), 0);

	assert!(Watch_Loop.Arm_After().is_none());

	let Ignored = Watch_Loop.Flush().expect("ignored flush dry run");

	assert!(Ignored.Dry_Run);

	assert_eq!(Ignored.Stages, 0);

	assert!(Ignored.Passed);

	assert!(Ignored.Impact.is_none());

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),

			Kind: Hosted::Watch::Kind::Modify,
		}),

		Hosted::Watch::Submit_Outcome::Accepted
	);

	let Arm = Watch_Loop.Arm_After().expect("pending event arms");

	assert_eq!(Arm.Delay, std::time::Duration::from_millis(250));

	assert_eq!(Watch_Loop.Pending(), 1);

	assert_eq!(Watch_Loop.Pump(Arm.Generation), Pump_Outcome::Pending);

	Clock.Advance_Millis(250);

	let Ready = Watch_Loop.Pump(Arm.Generation);

	match Ready {
		Pump_Outcome::Ready { Batch, Result } => {
			assert_eq!(
				Batch.Paths,

				vec![String::from(
					"Element/Maintain/Configuration/Source/Gate.rs"
				)]
			);

			let Report = Result.expect("dry plan run");

			assert!(Report.Dry_Run);

			assert_eq!(Report.Stages, 3);
		},

		Other => panic!("expected ready pump outcome, got {Other:?}"),
	}

	assert_eq!(Watch_Loop.Pending(), 0);

	assert!(Watch_Loop.Arm_After().is_none());

	let Empty = Watch_Loop.Flush().expect("empty flush dry run");

	assert!(Empty.Dry_Run);

	assert_eq!(Empty.Stages, 0);

	assert!(Empty.Passed);

	let _ = Watch_Loop.Dispose();

	assert!(Watch_Loop.Is_Closed());

	assert!(Watch_Loop.Arm_After().is_none());

	assert_eq!(Watch_Loop.Pending(), 0);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path: Root.join("Element/Maintain/Configuration/Source/Gate.rs"),

			Kind: Hosted::Watch::Kind::Modify,
		}),

		Hosted::Watch::Submit_Outcome::Closed
	);

	assert_eq!(Watch_Loop.Pump(999), Pump_Outcome::Closed);
}

#[test]
fn RunWithFailedVerificationStopsBeforeTestsAndReportsFailure() {

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("verification-failure");

	let Test_Called = Cell::new(false);

	let Report = Run_With(
		&Temp,

		&Plan,

		false,

		|Stages| {
			assert_eq!(Stages.len(), 3);

			Ok(None)
		},

		|_| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("gate"),

				Passed: false,

				Detail: String::from("failed"),
			}]
		},

		|_| {
			Test_Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	)
	.expect("run with failed verification");

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(!Report.Passed);

	assert_eq!(Report.Stages, 3);

	assert!(!Test_Called.get());

	assert_eq!(Report.Verification.len(), 1);

	assert!(!Report.Verification[0].Passed);

	assert_eq!(Report.Tests, LibraryMaintain::Test::Impact::Summary::default());
}

#[test]
fn RunWithStageErrorPropagatesBeforeVerificationAndTests() {

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("stage-error");

	let Verification_Called = Cell::new(false);

	let Test_Called = Cell::new(false);

	let Refused = Run_With(
		&Temp,

		&Plan,

		false,

		|_| Err(String::from("stage boom")),

		|_| {
			Verification_Called.set(true);

			Vec::new()
		},

		|_| {
			Test_Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	);

	let _ = std::fs::remove_dir_all(&Temp);

	let Why = Refused.expect_err("stage error must propagate");

	assert!(Why.contains("stage boom"));

	assert!(!Verification_Called.get());

	assert!(!Test_Called.get());
}

#[test]
fn RunWithTestErrorPropagatesAfterVerification() {

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Temp = Temp_Root("test-error");

	let Verification_Called = Cell::new(false);

	let Refused = Run_With(
		&Temp,

		&Plan,

		false,

		|_| Ok(None),

		|_| {
			Verification_Called.set(true);

			Vec::new()
		},

		|_| Err(String::from("test boom")),
	);

	let _ = std::fs::remove_dir_all(&Temp);

	let Why = Refused.expect_err("test error must propagate");

	assert!(Why.contains("test boom"));

	assert!(Verification_Called.get());
}

#[test]
fn ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache() {

	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("scenario-outcomes");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = &Temp;

	TestSupport::Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/Watch.toml",

		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"watch-scenario\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/Watch.toml",
	);

	let ID = Path.to_str().expect("scenario path").to_string();

	let First = LibraryMaintain::Build::Watch::Scenario_Outcomes(
		Root,

		&[ID.clone()],

		false,
	);

	assert_eq!(First.len(), 1);

	assert_eq!(First[0].Name, "Scenario:watch-scenario");

	assert!(First[0].Passed);

	assert_eq!(First[0].Detail, "ok");

	let Cached = LibraryMaintain::Build::Watch::Scenario_Outcomes(
		Root,

		&[ID.clone()],

		false,
	);

	assert_eq!(Cached.len(), 1);

	assert!(Cached[0].Passed);

	let Bypass =
		LibraryMaintain::Build::Watch::Scenario_Outcomes(Root, &[ID], true);

	assert_eq!(Bypass.len(), 1);

	assert!(Bypass[0].Passed);

	TestSupport::Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/WatchFail.toml",

		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"watch-failing\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":2}]' }\n",
	);

	let Fail_Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/WatchFail.toml",
	);

	let Fail_ID =
		Fail_Path.to_str().expect("failing scenario path").to_string();

	let Failed = LibraryMaintain::Build::Watch::Scenario_Outcomes(
		Root,

		&[Fail_ID],

		false,
	);

	assert_eq!(Failed.len(), 1);

	assert_eq!(Failed[0].Name, "Scenario:watch-failing");

	assert!(!Failed[0].Passed);

	assert!(Failed[0].Detail.contains("scenario watch-failing failed"));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:watch-scenario"
	}));

	assert!(!Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:watch-failing"
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn RunWithUnchangedPlanSkipsLockAndExecutors() {

	let Root = Repo_Root();

	let Plan =
		Map(&Root, &Batch::From_Paths(&Root, &[])).expect("unchanged plan");

	assert!(Plan.Is_Unchanged());

	let Temp = Temp_Root("run-with-unchanged");

	let Held = LibraryMaintain::Build::Transaction::Lock::Fn(&Temp)
		.expect("hold temp lock");

	let Called = Cell::new(false);

	let Report = Run_With(
		&Temp,

		&Plan,

		false,

		|_| {
			Called.set(true);

			Ok(None)
		},

		|_| {
			Called.set(true);

			Vec::new()
		},

		|_| {
			Called.set(true);

			Ok(LibraryMaintain::Test::Impact::Summary::default())
		},
	)
	.expect("unchanged run with lock held");

	drop(Held);

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(!Called.get());

	assert!(!Report.Dry_Run);

	assert!(Report.Passed);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());

	assert!(Report.Verification_Prune.is_none());

	assert!(Report.Impact.is_none());

	assert!(Report.Shard_Provenance.is_none());

	assert!(Report.Certificate_Outcomes.is_none());

	assert_eq!(Report.Tests, LibraryMaintain::Test::Impact::Summary::default());
}

#[test]
fn PlanAccessorsMatchStageWorkAndVerificationProjection() {

	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Json = Plan.To_JSON();

	let Json_Stages = Json["stages"].as_array().expect("stages array");

	assert_eq!(Json_Stages.len(), Plan.Stages.len());

	assert_eq!(
		Plan.Stage_Keys(),

		Plan.Stages.iter().map(|Each| Each.Key.clone()).collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_IDs(),

		Plan.Stages
			.iter()
			.map(|Each| Each.Stage.ID().to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_Keys(),

		Json_Stages
			.iter()
			.map(|Each| Each["key"].as_str().unwrap_or("").to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_IDs(),

		Json_Stages
			.iter()
			.map(|Each| Each["id"].as_str().unwrap_or("").to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Validator_Names(),

		Plan.Verification
			.Validators
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Gate_Names(),

		Plan.Verification
			.Gates
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Scenario_Names(),

		Plan.Verification
			.Scenarios
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Shard_Names(),

		Plan.Verification
			.Shards
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(Plan.Closure_Shard_Names(), Plan.Shards);

	assert_eq!(Json["closure_shards"], serde_json::json!(Plan.Shards));

	assert_eq!(Json["reasons"], serde_json::json!(Plan.Impact_Reasons));
}

use std::{
	cell::Cell,
	path::{Path, PathBuf},
};

use LibraryMaintain::Build::Watch::{
	Batch,
	Loop,
	Map,
	Normalize,
	Pump_Outcome,
	Run_With,
	Skipped,
};
