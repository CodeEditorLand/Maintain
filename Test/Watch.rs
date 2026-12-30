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

fn Temp_Root(Name:&str) -> PathBuf {
	let Base = TestSupport::Scratch::Dir::Fn(
		"land-watch-integration",
		&format!("{Name}-{}", Hosted::Time::Now_Nanos::Fn()),
	);

	std::fs::create_dir_all(Base.join("Target")).expect("temp target");

	Base
}

fn Gate_Plan(Root:&Path) -> LibraryMaintain::Build::Watch::Plan {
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
		Paths:vec![String::from("Target/Knowledge.redb#Contract.Service")],

		Offered:1,

		Dropped:0,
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

	let mut Ran_Stages:Vec<Vec<String>> = Vec::new();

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
			vec![LibraryMaintain::Gate::Outcome::Struct {
				Name:String::from("gate"),

				Passed:true,

				Detail:String::from("ok"),
			}]
		},
		|Tests| {
			Ok(LibraryMaintain::Test::Impact::Summary {
				Selected:Tests.Suites.len(),

				Passed:Tests.Suites.len(),

				Cached:0,

				Failed:0,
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
			Path:Root.join("Target").join("Knowledge.redb"),
			Kind:Hosted::Watch::Kind::Modify,
		}),
		Hosted::Watch::Submit_Outcome::Ignored
	);

	assert_eq!(
		Watch_Loop.Submit(Hosted::Watch::Event {
			Path:Root.join("Element/Maintain/Configuration/Source/Gate.rs"),
			Kind:Hosted::Watch::Kind::Modify,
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

	assert!(LibraryMaintain::Build::Watch::Prune_Plan(&Temp, &Plan, false)
		.is_none());

	let Report = LibraryMaintain::Build::Watch::Run(&Temp, &Plan, false)
		.expect("unchanged run");

	assert!(Report.Passed);

	assert!(!Report.Dry_Run);

	assert_eq!(Report.Stages, 0);

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());

	assert!(Report.Verification_Prune.is_none());

	assert!(LibraryMaintain::Validate::Incremental::Last_Prune().is_none());

	assert!(!Hosted::Stage::Read()
		.iter()
		.any(|Each| Each.Stage == "Maintain.Verify.CachePrune"));

	let Entries = Hosted::Stage::Cache::Manager_Of(&Temp).Entries();

	assert!(!Entries.iter().any(|Each| Each.Namespace == "maintain-impact"));

	let _ = std::fs::remove_dir_all(&Temp);
}

#[test]
fn WatchPruneLeavesGateOwnedNamespacesToGateTargetedPass() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("prune-gate-owned");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Temp);

	for (Namespace, Name) in [
		("maintain-gate", "Corrupt_Gate"),
		("maintain-typescript-validity", "Corrupt_TypeScript"),
		("maintain-test", "Corrupt_Test"),
	] {
		let Key = Hosted::Cache::Key::Key::Of(
			Namespace,
			Name,
			"producer-corrupt",
			"source-corrupt",
		)
		.expect("corrupt key");

		assert!(Manager
			.Write(&Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok());
	}

	let Report =
		LibraryMaintain::Build::Watch::Prune_Verification_Cache(&Temp);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(Report
		.Namespaces
		.iter()
		.any(|Each| Each.Namespace == "maintain-test"));

	let Remaining = Manager.Entries();

	assert!(Remaining.iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate"
	}));

	assert!(Remaining.iter().any(|Each| {
		Each.Namespace == "maintain-typescript-validity"
			&& Each.Name == "Corrupt_TypeScript"
	}));

	assert!(!Remaining.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Test"
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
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
