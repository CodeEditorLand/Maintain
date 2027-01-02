//! # Build::Watch::Tests: static file-change mapping and invalidation invariants
//!
//! ## Contract
//!
//! - `NormalizeStripsRootAndRejectsOutsideTraversalAndSkippedPaths`: absolute,
//!   relative and backslash paths normalize to root-relative slash paths;
//!   outside-root, parent traversal, `.git`, `Target/Knowledge.redb`, generated
//!   artifacts and default ignored segments are refused.
//! - `BatchNormalizesDeduplicatesAndSorts`: duplicate paths/events collapse to
//!   one ascending path; offered and dropped counters are exact.
//! - `UnchangedBatchMapsNothing`: an empty batch maps to the unchanged plan
//!   with no stage, shard, validator, gate or suite.
//! - `OrderCheckChangeSelectsOrderCheckAndDownstreamOnly`: a changed
//!   `Build/Order.rs` selects `order-check` plus its transitive dependents and
//!   not `rest-inspect-fact`; verification stays in selected mode.
//! - `GateChangeSelectsGateImplementationAndManualOnly`: a changed `Gate.rs`
//!   selects exactly `gate`, `implementation` and `manual` in DAG order.
//! - `UnmappedChangeFallsBackToEveryStageAndFullMatrix`: an unmapped file
//!   selects every semantic stage and the full verification fallback.
//! - `StoreChangeMapsKnowledgeShards`: a changed Store domain source maps to
//!   its `Validate::Shard` knowledge shard.
//! - `FactFamilySelectorMapsToFactFamiliesStagesAndShards`: a
//!   `Target/Knowledge.redb#Contract.Service` selector maps through
//!   `Validate::Impact::Query` to the `Service` fact family, its knowledge
//!   shard, the fact stage and the gate stage.
//! - `DryRunExecutesNothing`: `Run_With` in dry-run mode invokes no stage,
//!   verification or test executor.
//! - `RunWithExecutesOnlyPlannedStagesUnderTheLock`: `Run_With` invokes the
//!   stage executor with exactly the planned stages in DAG order, then the
//!   selected verification and test executors, and reports pass.
//! - `BusySingleBuilderLockRefusesBeforeAnyWork`: while another holder owns
//!   `Build::Transaction::Lock`, `Run_With` refuses and invokes no executor.
//! - `WatchPlanExposesImpactClosureCrossShardAndReasons`: an upstream fact
//!   input maps to fact families, producers, artifacts, owners, cross-shard and
//!   cross-owner invalidation edges and closure reasons in `Plan`,
//!   `Plan::To_JSON` and the affected stage's reasons.
//! - `WatchPlanClosureShardsIncludeCrossShardDependents`: a fact-family
//!   selector invalidates the dependent `Derived` shard through the graph
//!   closure and reports the `Contract -> Derived` edge.
//! - `MUST` use only read-only mapping against the checkout root and temporary
//!   directories for lock tests; no stage body, validator or test suite runs.

fn Repo_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn Temp_Root(Name: &str) -> PathBuf {
	let Base = std::env::temp_dir().join(format!(
		"land-watch-{Name}-{}-{}",
		std::process::id(),
		Hosted::Time::Now_Nanos::Fn()
	));

	std::fs::create_dir_all(Base.join("Target")).expect("temp target");

	Base
}

#[test]
fn NormalizeStripsRootAndRejectsOutsideTraversalAndSkippedPaths() {
	let Root = Path::new("D:/Land");

	assert_eq!(
		Normalize(
			Root,
			Path::new("D:/Land/Element/Common/TypeScript/Function/Clock.ts")
		),
		Some(String::from("Element/Common/TypeScript/Function/Clock.ts"))
	);

	assert_eq!(
		Normalize(
			Root,
			Path::new(
				"D:\\Land\\Element\\Maintain\\Configuration\\Source\\Build\\Watch.rs"
			)
		),
		Some(String::from(
			"Element/Maintain/Configuration/Source/Build/Watch.rs"
		))
	);

	assert_eq!(
		Normalize(
			Root,
			Path::new("Element/Maintain/Configuration/Source/Build/Watch.rs")
		),
		Some(String::from(
			"Element/Maintain/Configuration/Source/Build/Watch.rs"
		))
	);

	assert_eq!(Normalize(Root, Path::new("D:/Other/Land/File.rs")), None);

	assert_eq!(Normalize(Root, Path::new("Element/../Secret.rs")), None);

	assert_eq!(Normalize(Root, Path::new("D:/Land")), None);

	for Skipped_Path in [
		"Target/Knowledge.redb",
		"Target/Knowledge.redb#DerivedGenerationRegistry",
		"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",
		".config/land/generated/Profiles.toml",
		".git/index",
		"node_modules/pkg/index.js",
		"Element/Maintain/Documentation/Rust/index.html",
	] {
		assert!(Skipped(Skipped_Path), "{Skipped_Path} must be skipped");

		assert_eq!(
			Normalize(Root, Path::new(Skipped_Path)),
			None,
			"{Skipped_Path} must not enter a batch"
		);
	}

	assert!(!Skipped("Element/Maintain/Configuration/Source/Build/Watch.rs"));
}

#[test]
fn BatchNormalizesDeduplicatesAndSorts() {
	let Root = Path::new("D:/Land");

	let Batch = Batch::From_Paths(
		Root,
		&[
			String::from("Element/B.rs"),
			String::from("D:\\Land\\Element\\A.rs"),
			String::from("Element/B.rs"),
			String::from("Target/Knowledge.redb"),
			String::from("D:/Other/C.rs"),
		],
	);

	assert_eq!(
		Batch.Paths,
		vec![String::from("Element/A.rs"), String::from("Element/B.rs")]
	);

	assert_eq!(Batch.Offered, 5);

	assert_eq!(Batch.Dropped, 3);

	let Events = vec![
		Hosted::Watch::Event::Event {
			Path: PathBuf::from("D:/Land/Element/B.rs"),

			Kind: Hosted::Watch::Kind::Kind::Modify,
		},
		Hosted::Watch::Event::Event {
			Path: PathBuf::from("D:/Land/Element/B.rs"),

			Kind: Hosted::Watch::Kind::Kind::Remove,
		},
		Hosted::Watch::Event::Event {
			Path: PathBuf::from("D:/Land/Element/A.rs"),

			Kind: Hosted::Watch::Kind::Kind::Create,
		},
		Hosted::Watch::Event::Event {
			Path: PathBuf::from("D:/Land/.git/HEAD"),

			Kind: Hosted::Watch::Kind::Kind::Modify,
		},
	];

	let From_Events = Batch::From_Events(Root, &Events);

	assert_eq!(From_Events.Paths, Batch.Paths);

	assert_eq!(From_Events.Offered, 4);

	assert_eq!(From_Events.Dropped, 1);
}

#[test]
fn UnchangedBatchMapsNothing() {
	let Root = Repo_Root();

	let Plan = Map(&Root, &Batch::default()).expect("unchanged plan");

	assert!(Plan.Is_Unchanged());

	assert!(Plan.Stages.is_empty());

	assert!(Plan.Shard_Names().is_empty());

	assert!(Plan.Validator_Names().is_empty());

	assert!(Plan.Tests.Suites.is_empty());

	assert_eq!(
		Plan.Verification.Mode,
		crate::Validate::Select::Mode::Unchanged
	);

	assert_eq!(Plan.Tests.Mode, crate::Test::Impact::Mode::Unchanged);

	assert!(!Plan.Full_Fallback);
}

#[test]
fn OrderCheckChangeSelectsOrderCheckAndDownstreamOnly() {
	let Root = Repo_Root();

	let Batch = Batch::From_Paths(
		&Root,
		&[String::from("Element/Maintain/Configuration/Source/Build/Order.rs")],
	);

	let Plan = Map(&Root, &Batch).expect("order plan");

	assert!(!Plan.Full_Fallback);

	assert_eq!(Plan.Verification.Mode, crate::Validate::Select::Mode::Selected);

	let IDs = Plan.Stage_IDs();

	for Expected in ["order-check", "facts", "codegen", "gate", "manual"] {
		assert!(
			IDs.iter().any(|Each| Each == Expected),
			"missing stage {Expected} in {IDs:?}"
		);
	}

	assert!(!IDs.iter().any(|Each| Each == "rest-inspect-fact"));

	assert!(Plan.Stage_Keys().iter().any(|Each| Each == "order-check"));

	assert!(Plan.Owners.iter().any(|Each| Each == "Maintain"));
}

#[test]
fn GateChangeSelectsGateImplementationAndManualOnly() {
	let Root = Repo_Root();

	let Batch = Batch::From_Paths(
		&Root,
		&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
	);

	let Plan = Map(&Root, &Batch).expect("gate plan");

	assert!(!Plan.Full_Fallback);

	assert_eq!(
		Plan.Stage_IDs(),
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);

	assert_eq!(
		Plan.Stage_Keys(),
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);
}

#[test]
fn UnmappedChangeFallsBackToEveryStageAndFullMatrix() {
	let Root = Repo_Root();

	let Batch =
		Batch::From_Paths(&Root, &[String::from("Unknown/Changed.txt")]);

	let Plan = Map(&Root, &Batch).expect("fallback plan");

	assert!(Plan.Full_Fallback);

	assert_eq!(
		Plan.Verification.Mode,
		crate::Validate::Select::Mode::Full_Fallback
	);

	assert_eq!(Plan.Stages.len(), crate::Build::Pipeline::Stage::Enum::All().len());

	assert!(Plan.Stage_IDs().iter().any(|Each| Each == "rest-inspect-fact"));

	assert!(Plan.Stage_IDs().iter().any(|Each| Each == "manual"));
}

#[test]
fn StoreChangeMapsKnowledgeShards() {
	let Root = Repo_Root();

	let Changed = String::from("Substrate/Store/Source/Derived.rs");

	let Batch = Batch::From_Paths(&Root, &[Changed.clone()]);

	let Plan = Map(&Root, &Batch).expect("store plan");

	let Expected = crate::Validate::Shard::Of_Path(&Changed);

	assert!(!Expected.is_empty());

	assert_eq!(Plan.Shard_Names(), Expected);

	assert!(!Plan.Full_Fallback);
}

#[test]
fn FactFamilySelectorMapsToFactFamiliesStagesAndShards() {
	let Root = Repo_Root();

	let Batch = Batch {
		Paths: vec![String::from("Target/Knowledge.redb#Contract.Service")],

		Offered: 1,

		Dropped: 0,
	};

	let Plan = Map(&Root, &Batch).expect("fact family plan");

	assert!(Plan.Fact_Families.iter().any(|Each| Each == "Service"));

	assert!(!Plan.Shard_Names().is_empty());

	assert!(Plan.Stage_IDs().iter().any(|Each| Each == "rest-inspect-fact"));

	assert!(Plan.Stage_IDs().iter().any(|Each| Each == "gate"));
}

#[test]
fn DryRunExecutesNothing() {
	let Root = Repo_Root();

	let Plan = Map(
		&Root,
		&Batch::From_Paths(
			&Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("gate plan");

	let Called = Cell::new(false);

	let Report = Run_With(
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

			Ok(crate::Test::Impact::Summary::default())
		},
	)
	.expect("dry run");

	assert!(!Called.get());

	assert!(Report.Dry_Run);

	assert!(Report.Passed);

	assert_eq!(Report.Stages, Plan.Stages.len());

	assert!(Report.Pipeline.is_none());

	assert!(Report.Verification.is_empty());
}

#[test]
fn RunWithExecutesOnlyPlannedStagesUnderTheLock() {
	let Root = Repo_Root();

	let Plan = Map(
		&Root,
		&Batch::From_Paths(
			&Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("gate plan");

	let Temp = Temp_Root("run");

	let mut Ran_Stages: Vec<Vec<String>> = Vec::new();

	let mut Verification_Outcomes = 0usize;

	let mut Test_Suites = 0usize;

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
		|Selection| {
			Verification_Outcomes =
				Selection.Validators.len() + Selection.Gates.len();

			vec![crate::Gate::Outcome::GateOutcomeRow {
				Name: String::from("gate"),

				Passed: true,

				Detail: String::from("ok"),
			}]
		},
		|Tests| {
			Test_Suites = Tests.Suites.len();

			Ok(crate::Test::Impact::Summary {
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

	assert_eq!(Report.Stages, 3);

	assert_eq!(Ran_Stages.len(), 1);

	assert_eq!(
		Ran_Stages[0],
		vec![
			String::from("gate"),
			String::from("implementation"),
			String::from("manual"),
		]
	);

	assert!(Verification_Outcomes > 0);

	assert_eq!(Report.Tests.Selected, Test_Suites);

	assert_eq!(Report.Verification.len(), 1);

	assert!(Report.Verification[0].Passed);
}

#[test]
fn BusySingleBuilderLockRefusesBeforeAnyWork() {
	let Root = Repo_Root();

	let Plan = Map(
		&Root,
		&Batch::From_Paths(
			&Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("gate plan");

	let Temp = Temp_Root("busy");

	let Held =
		crate::Build::Transaction::Lock::Fn(&Temp).expect("hold temp lock");

	let Called = Cell::new(false);

	let Refused = Run_With(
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

			Ok(crate::Test::Impact::Summary::default())
		},
	);

	drop(Held);

	let _ = std::fs::remove_dir_all(&Temp);

	assert!(Refused.is_err());

	assert!(!Called.get());
}

#[test]
fn WatchPlanExposesImpactClosureCrossShardAndReasons() {
	let Root = Repo_Root();

	let Batch = Batch::From_Paths(
		&Root,
		&[String::from(
			"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
		)],
	);

	let Plan = Map(&Root, &Batch).expect("upstream plan");

	assert!(
		Plan.Fact_Families.iter().any(|Each| Each == "VSCodeSchema"),
		"{:?}",
		Plan.Fact_Families
	);

	assert!(
		Plan.Producers.iter().any(|Each| Each == "Maintain.Codegen.Protocol"),
		"{:?}",
		Plan.Producers
	);

	assert!(!Plan.Artifacts.is_empty());

	assert!(
		Plan.Impact_Owners.iter().any(|Each| Each == "Maintain"),
		"{:?}",
		Plan.Impact_Owners
	);

	assert!(!Plan.Cross_Shard.is_empty(), "cross-shard edges expected");

	assert!(!Plan.Cross_Owner.is_empty(), "cross-owner edges expected");

	assert!(
		Plan.Impact_Reasons
			.iter()
			.any(|Each| Each.contains("cross-shard invalidation")),
		"{:?}",
		Plan.Impact_Reasons
	);

	let JSON = Plan.To_JSON();

	assert_eq!(JSON["schema"], "Land.WatchPlan/1");

	assert_eq!(JSON["fact_families"], serde_json::json!(&Plan.Fact_Families));

	assert_eq!(JSON["producers"], serde_json::json!(&Plan.Producers));

	assert_eq!(JSON["impact_owners"], serde_json::json!(&Plan.Impact_Owners));

	assert!(JSON["cross_shard"].is_array());

	assert!(!JSON["cross_shard"].as_array().unwrap().is_empty());

	assert!(JSON["reasons"].is_array());

	let Stage = Plan
		.Stages
		.iter()
		.find(|Each| Each.Stage.ID() == "rest-inspect-fact")
		.expect("rest-inspect-fact stage");

	assert!(
		Stage.Reasons.iter().any(|Each| Each.contains("impact closure:")),
		"{:?}",
		Stage.Reasons
	);

	let Again = Map(&Root, &Batch).expect("upstream plan again");

	assert_eq!(Plan, Again);
}

#[test]
fn WatchPlanClosureShardsIncludeCrossShardDependents() {
	let Root = Repo_Root();

	let Batch = Batch {
		Paths: vec![String::from("Target/Knowledge.redb#Contract.Service")],

		Offered: 1,

		Dropped: 0,
	};

	let Plan = Map(&Root, &Batch).expect("fact plan");

	assert!(Plan.Fact_Families.iter().any(|Each| Each == "Service"));

	let Closure_Shards = Plan.Closure_Shard_Names();

	assert!(
		Closure_Shards.iter().any(|Each| Each == "Contract"),
		"{:?}",
		Closure_Shards
	);

	assert!(
		Closure_Shards.iter().any(|Each| Each == "Derived"),
		"cross-shard dependent Derived must be invalidated: {:?}",
		Closure_Shards
	);

	assert!(
		Plan.Cross_Shard.iter().any(|Each| Each.From == "Contract"),
		"{:?}",
		Plan.Cross_Shard
	);

	let JSON = Plan.To_JSON();

	assert_eq!(JSON["closure_shards"], serde_json::json!(&Closure_Shards));
}

use std::{
	cell::Cell,
	path::{Path, PathBuf},
};

use super::Schema::Const as Schema;
use super::Report_Schema::Const as Report_Schema;
use super::Maximum_Path_Length::Const as Maximum_Path_Length;
use super::Default_Delay_Millis::Const as Default_Delay_Millis;
use super::Default_Capacity::Const as Default_Capacity;
use super::Batch::Struct as Batch;
use super::Stage_Work::Struct as Stage_Work;
use super::Plan::Struct as Plan;
use super::Report::Struct as Report;
use super::Loop::Struct as Loop;
use super::Pump_Outcome::Enum as Pump_Outcome;
use super::Skipped::Fn as Skipped;
use super::Normalize::Fn as Normalize;
use super::Map::Fn as Map;
use super::Scenario_Outcomes::Fn as Scenario_Outcomes;
use super::Invalidate_Changed::Fn as Invalidate_Changed;
use super::Prune_Verification_Cache::Fn as Prune_Verification_Cache;
use super::Invalidate_Plan::Fn as Invalidate_Plan;
use super::Prune_Plan::Fn as Prune_Plan;
use super::Run::Fn as Run;
use super::Run_With::Fn as Run_With;
