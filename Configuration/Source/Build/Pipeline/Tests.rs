//! # Build::Pipeline::Tests: DAG ordering, affected selection, resume/skip and Build/Regenerate equivalence
//!
//! ## Contract
//!
//! - `Pipeline_Plan_Is_Acyclic_And_Ordered`: the Build and Regenerate plans are
//!   the exact declared DAG order; every selected dependency precedes its
//!   dependent; `Order_Stages` orders a subset by dependencies, not by the
//!   caller's order.
//! - `Every_Stage_Declares_Semantic_Identity`: every stage has a unique stable
//!   id/checkpoint key, label, owner, command, green/red state, owner inputs
//!   and input selectors, and only names known dependencies.
//! - `Affected_Selects_Producers_And_Transitive_Dependents`: changed paths mark
//!   their producers and every transitive dependent in DAG order; unrelated
//!   paths affect nothing.
//! - `Resume_Skips_Completed_Stages_And_Runs_From_The_Failure`: a failing stage
//!   never records; a second run resumes the completed stages (bodies not
//!   called) and runs only from the failed stage.
//! - `Disabled_Cache_Runs_Every_Stage_And_Records_No_Checkpoint`: with the
//!   shared cache disabled every stage body runs and no checkpoint is recorded.
//! - `Run_Stages_Runs_An_Affected_Subset_In_Dag_Order`: the watch seam runs
//!   only the requested subset, ordered by its dependencies.
//! - `Build_And_Regenerate_Share_Stages_And_Regenerate_Groups`: both selections
//!   share the common stage owners; Regenerate-only and Build-only stages stay
//!   in their surface; the five Regenerate groups map to the fine DAG stages
//!   in group order.
//! - `Stage_From_ID_Round_Trips_For_Impact_And_Watch_Selections`: every stage
//!   id resolves through `Stage::From_ID` and unknown ids resolve to `None`.
//! - `Report_Savings_And_JSONL_Use_Shared_Metrics_Owner`: report savings and
//!   JSONL delegate to the shared `Performance::Metrics` aggregation/line owner
//!   and carry the bypass flag.
//! - `Report_Records_Bypass_And_Resume_Across_Full_And_Incremental_Runs`: an
//!   incremental checkpoint hit resumes without running the body; a full bypass
//!   run records `Bypass=true`, `uncached`/`cache-disabled`, runs the body and
//!   never overwrites the recorded checkpoint; JSON/JSONL and
//!   `Performance::Metrics::Pipeline::Row::Struct` carry the same bypass and
//!   savings.
//! - `Report_Projects_Verification_Prune_And_Impact_Context`: additive
//!   `verification_prune`/`impact` context attached with
//!   `With_Verification_Prune`/`With_Impact` projects through JSON/JSONL and
//!   `Performance::Metrics::Pipeline::Row::Struct` without changing existing
//!   keys.
//! - `MUST` use temporary directories only, serialize every test and every
//!   environment mutation through one guard, and restore every variable.

fn Test_Digests(_Root: &Path, Node: Stage) -> Option<Checkpoint::Digests> {
	let Configuration = Checkpoint::Configuration_Digest(
		Node.Checkpoint_Key(),
		&[("stage", Node.ID()), ("test", "1")],
	);

	Some(Checkpoint::Digests::New(
		"test-input",
		"test-owner",
		&format!("Test.Pipeline.{}@1", Node.ID()),
		&Configuration,
	))
}

#[test]
fn Pipeline_Plan_Is_Acyclic_And_Ordered() {
	let Regenerate =
		Plan(Path::new("."), Selection::Regenerate).expect("regenerate plan");

	assert_eq!(
		Regenerate,
		vec![
			Stage::RestInspectFact,
			Stage::OrderCheck,
			Stage::Facts,
			Stage::Codegen,
			Stage::Derivations,
			Stage::StateAuthorityPublish,
			Stage::StoreCompact,
			Stage::Gate,
			Stage::Manual,
		]
	);

	let Build = Plan(Path::new("."), Selection::Build).expect("build plan");

	assert_eq!(
		Build,
		vec![
			Stage::OrderCheck,
			Stage::Facts,
			Stage::Codegen,
			Stage::Derivations,
			Stage::StateAuthorityPublish,
			Stage::RegistryProjectionPublish,
			Stage::Gate,
		]
	);

	for Ordered in [&Regenerate, &Build] {
		for (Index, Node) in Ordered.iter().enumerate() {
			for Dep in Node.Dependencies() {
				if let Some(At) = Ordered.iter().position(|Each| Each == Dep) {
					assert!(
						At < Index,
						"{} must run before {}",
						Dep.ID(),
						Node.ID()
					);
				}
			}
		}
	}

	let Tail = super::Graph::Order_Stages::Fn(&[
		Stage::Manual,
		Stage::Gate,
	])
	.expect("dependency-ordered subset");

	assert_eq!(Tail, vec![Stage::Gate, Stage::Manual]);
}

#[test]
fn Every_Stage_Declares_Semantic_Identity() {
	let mut IDs: Vec<&str> = Vec::new();

	let mut Keys: Vec<&str> = Vec::new();

	for (Index, Node) in Stage::All().iter().enumerate() {
		assert_eq!(Node.Order() as usize, Index + 1);

		assert!(!Node.ID().is_empty());

		assert_eq!(Node.ID(), Node.Checkpoint_Key());

		assert!(!Node.Label().is_empty());

		assert!(!Node.Owner().is_empty());

		assert!(!Node.Command().is_empty());

		assert!(!Node.Green().is_empty());

		assert!(!Node.Red().is_empty());

		assert!(!Node.Owner_Inputs().is_empty());

		assert!(!Node.Inputs().is_empty());

		assert!(!IDs.contains(&Node.ID()));

		assert!(!Keys.contains(&Node.Checkpoint_Key()));

		IDs.push(Node.ID());

		Keys.push(Node.Checkpoint_Key());

		for Dep in Node.Dependencies() {
			assert!(
				Stage::All().contains(Dep),
				"{} names unknown dependency {}",
				Node.ID(),
				Dep.ID()
			);
		}
	}
}

#[test]
fn Affected_Selects_Producers_And_Transitive_Dependents() {
	let Root = Path::new(".");

	let Manual = Affected(
		Root,
		&[String::from("Element/Maintain/Manual/Source/Run.rs")],
	)
	.expect("manual affected");

	assert_eq!(Manual, vec![Stage::Manual]);

	for Path in [
		"Element/Maintain/Configuration/Source/Manual/Catalog.rs",
		"Element/Maintain/Configuration/Source/Manual/Run.rs",
	] {
		let Manual = Affected(Root, &[String::from(Path)])
			.expect("manual source affected");

		assert_eq!(Manual, vec![Stage::Manual]);
	}

	let Codegen = Affected(
		Root,
		&[String::from(
			"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs",
		)],
	)
	.expect("codegen affected");

	assert!(Codegen.contains(&Stage::Codegen));

	assert!(Codegen.contains(&Stage::Derivations));

	assert!(Codegen.contains(&Stage::Gate));

	assert!(Codegen.contains(&Stage::Manual));

	assert!(!Codegen.contains(&Stage::RestInspectFact));

	let Empty =
		Affected(Root, &[String::from("README.md")]).expect("unaffected path");

	assert!(Empty.is_empty());

	let Ordered = Affected(Root, &[String::from("Target/Knowledge.redb")])
		.expect("affected store");

	assert!(!Ordered.is_empty());

	for (Index, Node) in Ordered.iter().enumerate() {
		for Dep in Node.Dependencies() {
			if let Some(At) = Ordered.iter().position(|Each| Each == Dep) {
				assert!(At < Index);
			}
		}
	}
}

#[test]
fn Resume_Skips_Completed_Stages_And_Runs_From_The_Failure() {
	let _Serial = Serial();

	let Temp = Temp::Create("pipeline-resume");

	let Root = &Temp.Root;

	let _Shared = Environment_Guard::Isolate(Root);

	let _Reactor = Environment_Guard::Set("LAND_REACTOR_BUILD", Some("1"));

	let mut Calls: Vec<Stage> = Vec::new();

	let First =
		Run_With(Root, Selection::Build, Test_Digests, |Node, _Root| {
			Calls.push(Node);

			if Node == Stage::Gate {
				return Err(String::from("gate failed: synthetic"));
			}

			Ok(Stage_Result::New(false, "ok"))
		});

	assert!(First.is_err());

	assert_eq!(Calls, Plan(Root, Selection::Build).expect("build plan"));

	let mut Second_Calls: Vec<Stage> = Vec::new();

	let Second =
		Run_With(Root, Selection::Build, Test_Digests, |Node, _Root| {
			Second_Calls.push(Node);

			Ok(Stage_Result::New(false, "ok"))
		})
		.expect("second run");

	assert_eq!(Second_Calls, vec![Stage::Gate]);

	assert_eq!(Second.Ran().len(), 1);

	assert_eq!(
		Second.Resumed().len(),
		Plan(Root, Selection::Build).expect("build plan").len() - 1
	);

	assert!(
		Second
			.Outcome(Stage::Gate)
			.map(|Each| Each.Status == Status::Ran)
			.unwrap_or(false)
	);
}

#[test]
fn Disabled_Cache_Runs_Every_Stage_And_Records_No_Checkpoint() {
	let _Serial = Serial();

	let Temp = Temp::Create("pipeline-disabled");

	let Root = &Temp.Root;

	let _Shared = Environment_Guard::Isolate(Root);

	let _Reactor = Environment_Guard::Set("LAND_REACTOR_BUILD", Some("0"));

	let mut Calls: Vec<Stage> = Vec::new();

	let Report =
		Run_With(Root, Selection::Regenerate, Test_Digests, |Node, _Root| {
			Calls.push(Node);

			Ok(Stage_Result::New(false, "ok"))
		})
		.expect("disabled-cache run");

	assert_eq!(
		Calls,
		Plan(Root, Selection::Regenerate).expect("regenerate plan")
	);

	assert_eq!(Report.Resumed().len(), 0);

	assert_eq!(Report.Ran().len(), Calls.len());

	let Configuration = Checkpoint::Configuration_Digest(
		Stage::Gate.Checkpoint_Key(),
		&[("stage", Stage::Gate.ID()), ("test", "1")],
	);

	let Digests = Checkpoint::Digests::New(
		"test-input",
		"test-owner",
		&format!("Test.Pipeline.{}@1", Stage::Gate.ID()),
		&Configuration,
	);

	assert!(!Checkpoint::Is_Current(
		Root,
		Stage::Gate.Checkpoint_Key(),
		&Digests
	));
}

#[test]
fn Run_Stages_Runs_An_Affected_Subset_In_Dag_Order() {
	let _Serial = Serial();

	let Temp = Temp::Create("pipeline-subset");

	let Root = &Temp.Root;

	let _Shared = Environment_Guard::Isolate(Root);

	let _Reactor = Environment_Guard::Set("LAND_REACTOR_BUILD", Some("0"));

	let mut Calls: Vec<Stage> = Vec::new();

	let Report = super::Execution::Run_Stages_With::Fn(
		Root,
		&[Stage::Manual],
		Test_Digests,
		|Node, _Root| {
			Calls.push(Node);

			Ok(Stage_Result::New(false, "ok"))
		},
	)
	.expect("affected subset");

	assert_eq!(Calls, vec![Stage::Manual]);

	assert_eq!(Report.Stages.len(), 1);

	assert!(Report.Selection.is_none());
}

#[test]
fn Build_And_Regenerate_Share_Stages_And_Regenerate_Groups() {
	let Build = Plan(Path::new("."), Selection::Build).expect("build plan");

	let Regenerate =
		Plan(Path::new("."), Selection::Regenerate).expect("regenerate plan");

	let Common = [
		Stage::OrderCheck,
		Stage::Facts,
		Stage::Codegen,
		Stage::Derivations,
		Stage::StateAuthorityPublish,
		Stage::Gate,
	];

	for Node in Common {
		assert!(Build.contains(&Node), "build plan must contain {}", Node.ID());

		assert!(
			Regenerate.contains(&Node),
			"regenerate plan must contain {}",
			Node.ID()
		);
	}

	for Node in &Build {
		assert!(
			!matches!(
				*Node,
				Stage::RestInspectFact
					| Stage::StoreCompact
					| Stage::Manual
			),
			"build plan must not contain regenerate-only {}",
			Node.ID()
		);
	}

	for Node in &Regenerate {
		assert!(
			!matches!(
				*Node,
				Stage::RegistryProjectionPublish
			),
			"regenerate plan must not contain build-only {}",
			Node.ID()
		);
	}

	let Groups = crate::Regenerate::Stage::RegenerateStageEnum::All();

	assert_eq!(Groups.len(), 6);

	let mut Last: Option<usize> = None;

	for (Index, Group) in Groups.iter().enumerate() {
		assert_eq!(Group.Order() as usize, Index + 1);

		assert!(!Group.Stages().is_empty());

		for Node in Group.Stages() {
			let At = Regenerate
				.iter()
				.position(|Each| Each == Node)
				.unwrap_or_else(|| {
					panic!(
						"group {} stage {} missing",
						Group.Label(),
						Node.ID()
					)
				});

			if let Some(Previous) = Last {
				assert!(
					At > Previous,
					"group {} must follow earlier groups",
					Group.Label()
				);
			}

			Last = Some(At);
		}
	}
}

#[test]
fn Stage_From_ID_Round_Trips_For_Impact_And_Watch_Selections() {
	for Node in Stage::All() {
		assert_eq!(Stage::From_ID(Node.ID()), Some(*Node));
	}

	assert_eq!(Stage::From_ID("unknown-stage"), None);

	let Affected = Affected(
		Path::new("."),
		&[String::from(
			"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs",
		)],
	)
	.expect("affected codegen");

	for Node in &Affected {
		assert_eq!(Stage::From_ID(Node.ID()), Some(*Node));
	}
}

#[test]
fn Report_Savings_And_JSONL_Use_Shared_Metrics_Owner() {
	let Report = super::Report::Struct {
		Selection: Some(Selection::Regenerate),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,

		Stages: vec![
			super::Stage_Outcome::Struct {
				Stage: Stage::OrderCheck,

				ID: Stage::OrderCheck.ID().to_string(),

				Status: Status::Resumed,

				Cache: Some(Hosted::Stage::Cache_Status::Hit),

				Why: Some(Hosted::Stage::Why_Rebuilt::Current),

				Changed: false,

				Detail: String::from("checkpoint current"),
			},
			super::Stage_Outcome::Struct {
				Stage: Stage::Codegen,

				ID: Stage::Codegen.ID().to_string(),

				Status: Status::Ran,

				Cache: None,

				Why: None,

				Changed: true,

				Detail: String::from("codegen complete"),
			},
			super::Stage_Outcome::Struct {
				Stage: Stage::Gate,

				ID: Stage::Gate.ID().to_string(),

				Status: Status::Failed,

				Cache: Some(Hosted::Stage::Cache_Status::Miss),

				Why: Some(Hosted::Stage::Why_Rebuilt::Cold),

				Changed: false,

				Detail: String::from("gate failed"),
			},
		],
	};

	let Savings = Report.Cache_Savings();

	let Expected = crate::Performance::Metrics::Stage::Outcome_Savings::Fn(&[
		crate::Performance::Metrics::Stage::Outcome_Row::Struct {
			Cache: Some(Hosted::Stage::Cache_Status::Hit),
			Ran: false,
			Resumed: true,
			Failed: false,
		},
		crate::Performance::Metrics::Stage::Outcome_Row::Struct {
			Cache: None,
			Ran: true,
			Resumed: false,
			Failed: false,
		},
		crate::Performance::Metrics::Stage::Outcome_Row::Struct {
			Cache: Some(Hosted::Stage::Cache_Status::Miss),
			Ran: false,
			Resumed: false,
			Failed: true,
		},
	]);

	assert_eq!(Savings, Expected);

	assert_eq!(Savings["stages"], 3);

	assert_eq!(Savings["ran"], 1);

	assert_eq!(Savings["resumed"], 1);

	assert_eq!(Savings["failed"], 1);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["misses"], 1);

	let Json = Report.To_JSON();

	assert_eq!(Json["savings"], Savings);

	assert_eq!(Json["selection"], "regenerate");

	assert_eq!(Json["passed"], true);

	assert_eq!(Json["bypass"], false);

	assert!(Json["impact"].is_null());

	assert!(Json["verification_prune"].is_null());

	assert!(Json["shard_provenance"].is_null());

	assert!(Json["certificate_outcomes"].is_null());

	let Jsonl = Report.To_JSONL();

	let Lines: Vec<serde_json::Value> = Jsonl
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 4);

	assert_eq!(Lines[0]["kind"], "stage");

	assert_eq!(Lines[0]["status"], "resumed");

	assert_eq!(Lines[0]["why"], "current");

	assert_eq!(Lines[1]["kind"], "stage");

	assert_eq!(Lines[2]["kind"], "stage");

	assert_eq!(Lines[3]["kind"], "savings");

	assert_eq!(Lines[3]["savings"], Savings);

	assert_eq!(Lines[3]["bypass"], false);

	assert!(Lines[3].get("impact").is_some());

	assert!(Lines[3]["impact"].is_null());

	assert!(Lines[3]["verification_prune"].is_null());

	assert!(Lines[3]["shard_provenance"].is_null());

	assert!(Lines[3]["certificate_outcomes"].is_null());
}

#[test]
fn Report_Records_Bypass_And_Resume_Across_Full_And_Incremental_Runs() {
	let _Serial = Serial();

	let Temp = Temp::Create("pipeline-bypass");

	let Root = &Temp.Root;

	let _Shared = Environment_Guard::Isolate(Root);

	let _Reactor = Environment_Guard::Set("LAND_REACTOR_BUILD", Some("0"));

	let Selected = [Stage::Gate];

	let First =
		super::Execution::Run_Stages_With::Fn(Root, &Selected, Test_Digests, |Node, _Root| {
			assert_eq!(Node, Stage::Gate);

			Ok(Stage_Result::New(false, "ok"))
		})
		.expect("initial subset run");

	assert!(!First.Bypass);

	assert!(First.Verification_Prune.is_none());

	assert!(First.Impact.is_none());

	assert_eq!(First.Ran().len(), 1);

	let Digests = Test_Digests(Root, Stage::Gate).expect("gate digests");

	assert!(
		Checkpoint::Is_Current(Root, Stage::Gate.Checkpoint_Key(), &Digests),
		"a non-forced successful stage records its checkpoint"
	);

	let mut Second_Calls: Vec<Stage> = Vec::new();

	let Second =
		super::Execution::Run_Stages_With::Fn(Root, &Selected, Test_Digests, |Node, _Root| {
			Second_Calls.push(Node);

			Ok(Stage_Result::New(false, "unexpected rerun"))
		})
		.expect("resumed subset run");

	assert!(
		Second_Calls.is_empty(),
		"a current checkpoint skips the stage body"
	);

	assert!(!Second.Bypass);

	assert_eq!(Second.Resumed().len(), 1);

	let Resumed = Second.Outcome(Stage::Gate).expect("gate outcome");

	assert_eq!(Resumed.Status, Status::Resumed);

	assert_eq!(Resumed.Cache, Some(Hosted::Stage::Cache_Status::Hit));

	assert_eq!(Resumed.Why, Some(Hosted::Stage::Why_Rebuilt::Current));

	assert_eq!(Resumed.Detail, "checkpoint current");

	let mut Full_Calls: Vec<Stage> = Vec::new();

	let Full = super::Execution::Run_Stages_Full_With::Fn(
		Root,
		&Selected,
		Test_Digests,
		|Node, _Root| {
			Full_Calls.push(Node);

			Ok(Stage_Result::New(true, "full"))
		},
	)
	.expect("full bypass subset run");

	assert_eq!(
		Full_Calls,
		vec![Stage::Gate],
		"full bypass always runs the body"
	);

	assert!(Full.Bypass);

	assert!(Full.Verification_Prune.is_none());

	assert!(Full.Impact.is_none());

	assert_eq!(Full.Ran().len(), 1);

	let Ran = Full.Outcome(Stage::Gate).expect("full gate outcome");

	assert_eq!(Ran.Status, Status::Ran);

	assert_eq!(Ran.Cache, Some(Hosted::Stage::Cache_Status::Uncached));

	assert_eq!(Ran.Why, Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled));

	assert!(
		Checkpoint::Is_Current(Root, Stage::Gate.Checkpoint_Key(), &Digests),
		"full bypass must not overwrite or clear the recorded checkpoint"
	);

	let Json = Full.To_JSON();

	assert_eq!(Json["bypass"], true);

	assert_eq!(Json["stages"][0]["status"], "ran");

	assert_eq!(Json["stages"][0]["cache"], "uncached");

	assert_eq!(Json["stages"][0]["why"], "cache-disabled");

	assert_eq!(Second.To_JSON()["bypass"], false);

	let Lines: Vec<serde_json::Value> = Full
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines[1]["kind"], "savings");

	assert_eq!(Lines[1]["bypass"], true);

	assert_eq!(Lines[1]["savings"]["uncached"], 1);

	let Row =
		crate::Performance::Metrics::Pipeline::Row::Struct::From_Report(&Full);

	assert!(Row.Bypass);

	assert_eq!(Row.Savings.Uncached, 1);

	assert_eq!(Row.Savings.Ran, 1);
}

#[test]
fn Report_Projects_Verification_Prune_And_Impact_Context() {
	let Prune = crate::Validate::Incremental::Prune_Report {
		Scanned: 5,

		Kept: 3,

		Pruned: 1,

		Corrupt: 1,

		..Default::default()
	};

	let mut Closure = crate::Validate::Impact::Closure::Empty(
		crate::Validate::Select::Mode::Full,
	);

	Closure.Stages.push(Stage::Gate.ID().to_string());

	Closure.Owners.push(String::from("Maintain"));

	let Report = super::Report::Struct {
		Selection: Some(Selection::Build),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	}
	.With_Verification_Prune(Prune.clone())
	.With_Impact(Closure.clone());

	assert_eq!(Report.Verification_Prune.as_ref(), Some(&Prune));

	assert_eq!(Report.Impact.as_ref(), Some(&Closure));

	let Json = Report.To_JSON();

	assert_eq!(Json["verification_prune"]["pruned"], 1);

	assert_eq!(Json["verification_prune"]["scanned"], 5);

	assert_eq!(Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Json["impact"]["stages"][0], Stage::Gate.ID());

	assert_eq!(Json["impact"]["owners"][0], "Maintain");

	assert!(Json["shard_provenance"].is_null());

	assert!(Json["certificate_outcomes"].is_null());

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 1);

	assert_eq!(Lines[0]["kind"], "savings");

	assert_eq!(Lines[0]["verification_prune"]["pruned"], 1);

	assert_eq!(Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	let Row = crate::Performance::Metrics::Pipeline::Row::Struct::From_Report(
		&Report,
	);

	assert_eq!(Row.Verification_Prune.as_ref(), Some(&Prune));

	let Impact = Row.Impact.as_ref().expect("impact row");

	assert_eq!(Impact.Mode, "full");

	assert_eq!(Impact.Stages.Value(), 1);

	assert_eq!(Impact.Owners.Value(), 1);
}

struct Environment_Guard {
	Name: &'static str,

	Saved: Option<OsString>,
}

impl Environment_Guard {
	fn Set(Name: &'static str, Value: Option<&str>) -> Self {
		let Saved = Hosted::Environment::Read::OS(Name);

		// SAFETY: every test in this module holds Serial() and restores the
		// previous value through Drop before the next test runs.
		unsafe {
			match Value {
				Some(Value) => std::env::set_var(Name, Value),

				None => std::env::remove_var(Name),
			}
		}

		Environment_Guard { Name, Saved }
	}

	fn Isolate(Root: &Path) -> Self {
		Self::Set(
			"LAND_SHARED_CACHE",
			Some(&Root.join("Target/build-reactor").to_string_lossy()),
		)
	}
}

impl Drop for Environment_Guard {
	fn drop(&mut self) {
		// SAFETY: see Environment_Guard::Set.
		unsafe {
			match &self.Saved {
				Some(Value) => std::env::set_var(self.Name, Value),

				None => std::env::remove_var(self.Name),
			}
		}
	}
}

struct Temp {
	Root: PathBuf,
}

impl Temp {
	fn Create(Label: &str) -> Self {
		static NEXT: AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-maintain-pipeline-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Target"))
			.expect("create temporary root");

		Temp { Root }
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

static SERIAL: Mutex<()> = Mutex::new(());

fn Serial() -> std::sync::MutexGuard<'static, ()> {
	SERIAL.lock().unwrap_or_else(|Each| Each.into_inner())
}

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

/// The one stage descriptor table is internally consistent and projects to
/// valid Container rows; the consistency gate reports the same result.
#[test]
fn Stage_Descriptors_Are_Consistent_And_Project_To_Valid_Containers() {
	Validate_Descriptors().expect("stage descriptors validate");

	let Containers = Stage::Containers();

	assert_eq!(Containers.len(), Stage::All().len());

	for (Index, Container) in Containers.iter().enumerate() {
		assert_eq!(Container.Body.ID, Stage::All()[Index].ID());

		assert_eq!(Container.Body.Order, Index as u8 + 1);

		assert!(Container.Validate().is_ok());
	}

	let Report = crate::Validate::Check::Stage_Descriptors::Run(
		&::ValidateModel::Options::ValidateModelOptionsRow::default(),
	);

	assert!(Report.Ok(false), "stage-descriptors validator passes");
}

#[test]
fn Selection_Table_Covers_Both_CLI_Surfaces() {
	assert_eq!(Selection::ALL.len(), 2);

	assert_eq!(
		Selection::All().to_vec(),
		vec![Selection::Build, Selection::Regenerate]
	);

	assert_eq!(Selection::Build.Label(), "build");

	assert_eq!(Selection::Regenerate.Label(), "regenerate");

	let Build = Selection::Build.Stages();

	assert!(Build.contains(&Stage::OrderCheck));

	assert!(Build.contains(&Stage::Gate));

	assert!(!Build.contains(&Stage::RestInspectFact));

	assert!(!Build.contains(&Stage::StoreCompact));

	let Regenerate = Selection::Regenerate.Stages();

	assert!(Regenerate.contains(&Stage::RestInspectFact));

	assert!(Regenerate.contains(&Stage::StoreCompact));

	assert!(Regenerate.contains(&Stage::Manual));

	assert!(!Regenerate.contains(&Stage::RegistryProjectionPublish));
}

use super::{
	Execution::Run_With::Fn as Run_With,
	Graph::{
		Affected::Fn as Affected,
		Plan::Fn as Plan,
		Validate_Descriptors::Fn as Validate_Descriptors,
	},
	Selection::Enum as Selection,
	Stage::Enum as Stage,
	Stage_Result::Struct as Stage_Result,
	Status::Enum as Status,
};
use crate::Regenerate::Checkpoint;
