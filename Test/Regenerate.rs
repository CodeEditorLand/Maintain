//! # Regenerate: semantic checkpoint/resume tests over the shared verification ledger
//!
//! ## Contract
//!
//! - `ResumeAfterGateFailureSkipsCompletedStages`: a first run executes stages
//!   1-5, stage 5 (`MaintainGate`) fails and stages 6-7 never run; the
//!   completed stages 1-4 stay current, and the second run resumes at stage 5,
//!   then runs stages 6-7 and records every stage.
//! - `PipelineResumeAfterGateFailureSkipsCompletedStages`: the shared
//!   `Build::Pipeline::Run_Stages_With` DAG resumes completed stages before a
//!   failed Gate and runs only Gate and Implementation on the second pass.
//! - `ChangedSemanticDigestInvalidatesOnlyTheAffectedStage`: changing one
//!   stage's input, owner, generator or configuration digest reruns only that
//!   stage and explains the stale identity (`Input_Changed`,
//!   `Generator_Changed`, `Configuration_Changed`); unchanged stages resume.
//! - `SemanticIdentityIsStableAcrossFileMetadataChanges`: a checkpoint identity
//!   built from content digests is unchanged when a file's modification time
//!   changes without its bytes changing, and changes when its bytes change;
//!   identity and outcome digests are deterministic.
//! - `DisabledCacheNeverSkipsOrRecords`: with `LAND_REACTOR_BUILD=0` every
//!   stage body runs, `Record` is false and no checkpoint is current.
//! - `AlteredOutcomeRowIsAMiss`: a recorded marker whose outcome row differs
//!   from the canonical pass digest is an `Output_Changed` miss.
//! - `StageKeysAndOutcomeRowsAreSemantic`: the canonical stage keys come from
//!   `Build::Pipeline::Stage::ID()` (one owner, no parallel table), are
//!   distinct safe lowercase identifiers, the namespace is
//!   `maintain-regenerate`, and outcome rows come from the shared verification
//!   ledger.
//! - `FullBypassRerunsRecordedStagesAndReportExposesJsonAndSavings`: a recorded
//!   checkpoint resumes under `Run_Stages_With`, while `Run_Stages_Full_With`
//!   reruns the stage body uncached without overwriting the checkpoint; the
//!   Full report JSON/JSONL carries `bypass`, stage rows, null
//!   `impact`/`verification_prune`, `shard_provenance`/ `certificate_outcomes`
//!   keys and exactly one `kind=shard-provenance` and one
//!   `kind=certificate-outcomes` JSONL line.
//! - `MUST` use temporary directories only, serialize every test and every
//!   environment mutation through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - Exercises the checkpoint seam (`Checkpoint::Resume_Or_Run`/`Probe`/
//!   `Record`) and the DAG seam (`Build::Pipeline::Run_Stages_With`); it does
//!   not run the real Rest/Maintain stage bodies.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
	time::{Duration, SystemTime},
};

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::{
	Build::{Pipeline, Pipeline::Stage as DAG},
	Regenerate::Checkpoint,
};

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-regenerate",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

/// The seven ordered stage keys (the DAG owner's canonical ids) and their
/// semantic generator identities.
fn Stages() -> [(&'static str, &'static str); 7] {
	[
		(DAG::RestInspectFact.ID(), "Rest.Fact.Stage@1"),
		(DAG::Codegen.ID(), "Maintain.Codegen.All@1"),
		(DAG::Derivations.ID(), "Maintain.Derivation.Catalog@1"),
		(DAG::Provenance.ID(), "Maintain.Provenance@1"),
		(DAG::Gate.ID(), "Maintain.Gate@1"),
		(DAG::Implementation.ID(), "Maintain.Implementation@1"),
		(DAG::Manual.ID(), "Maintain.Manual@2"),
	]
}

fn Stage_Digests(
	Key: &str,

	Input: &str,

	Owner: &str,

	Generator: &str,

	Options: &[(&str, &str)],
) -> Checkpoint::Digests {

	Checkpoint::Digests::New(
		&Hosted::Stage::Digest_Parts(&["land.test-stage-input/1", Key, Input]),

		&Hosted::Stage::Digest_Parts(&["land.test-stage-owner/1", Key, Owner]),

		Generator,

		&Checkpoint::Configuration_Digest(Key, Options),
	)
}

fn Default_Digests(Key: &str) -> Checkpoint::Digests {

	let Generator = Stages()
		.iter()
		.find(|(Each, _)| *Each == Key)
		.map(|(_, Generator)| *Generator)
		.expect("known stage key");

	Stage_Digests(Key, "input-v1", "owner-v1", Generator, &[])
}

fn Run_Stages<F>(
	Root: &Path,

	Digests_For: F,

	Log: &mut Vec<String>,

	Gate_Passes: bool,
) -> Result<(), String>
where
	F: Fn(&str) -> Checkpoint::Digests, {

	for (Key, _) in Stages() {
		let Digests = Digests_For(Key);

		Checkpoint::Resume_Or_Run(Root, Key, &Digests, || {
			Log.push(Key.to_string());

			if Key == DAG::Gate.ID() && !Gate_Passes {
				return Err(String::from("regenerate gate failed"));
			}

			Ok(())
		})?;
	}

	Ok(())
}

fn Logged(Log: &[String]) -> Vec<&str> {

	Log.iter().map(String::as_str).collect()
}

#[test]
fn ResumeAfterGateFailureSkipsCompletedStages() {

	let _Serial = Serial::Fn();

	let Temp = Temp("resume");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let mut Log: Vec<String> = Vec::new();

	let First = Run_Stages(Root, Default_Digests, &mut Log, false);

	assert!(First.is_err(), "gate failure must refuse the run");

	assert_eq!(
		Logged(&Log),

		vec![
			DAG::RestInspectFact.ID(),

			DAG::Codegen.ID(),

			DAG::Derivations.ID(),

			DAG::Provenance.ID(),

			DAG::Gate.ID(),
		],

		"the first run stops at the failing gate"
	);

	let Ordered = Stages();

	for (Key, _) in &Ordered[..4] {
		assert!(
			Checkpoint::Is_Current(Root, Key, &Default_Digests(Key)),

			"completed stage {Key} must stay current after a later failure"
		);
	}

	assert!(!Checkpoint::Is_Current(
		Root,

		DAG::Gate.ID(),

		&Default_Digests(DAG::Gate.ID())
	));

	assert!(!Checkpoint::Is_Current(
		Root,

		DAG::Manual.ID(),

		&Default_Digests(DAG::Manual.ID())
	));

	Log.clear();

	let Second = Run_Stages(Root, Default_Digests, &mut Log, true);

	assert!(Second.is_ok(), "fixed gate must pass: {Second:?}");

	assert_eq!(
		Logged(&Log),

		vec![DAG::Gate.ID(), DAG::Implementation.ID(), DAG::Manual.ID()],

		"the second run resumes at the failed gate and skips stages 1-4"
	);

	for (Key, _) in &Stages() {
		assert!(
			Checkpoint::Is_Current(Root, Key, &Default_Digests(Key)),

			"stage {Key} must be current after the resumed run"
		);
	}
}

#[test]
fn PipelineResumeAfterGateFailureSkipsCompletedStages() {

	let _Serial = Serial::Fn();

	let Temp = Temp("pipeline-resume");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Selected = [
		DAG::OrderCheck,

		DAG::Codegen,

		DAG::Derivations,

		DAG::Provenance,

		DAG::Gate,

		DAG::Implementation,
	];

	let Digests = |_Root: &Path, Node: DAG| {
		Some(Stage_Digests(
			Node.ID(),

			"input-v1",

			"owner-v1",

			&format!("Test.Pipeline.{}@1", Node.ID()),

			&[],
		))
	};

	let mut Log: Vec<String> = Vec::new();

	let mut Gate_Passes = false;

	let First =
		Pipeline::Run_Stages_With(Root, &Selected, Digests, |Node, _Root| {
			Log.push(Node.ID().to_string());

			if Node == DAG::Gate && !Gate_Passes {
				return Err(String::from("regenerate gate failed"));
			}

			Ok(Pipeline::Stage_Result::New(false, "ok"))
		});

	assert!(First.is_err(), "a failed gate must refuse the pipeline");

	assert_eq!(
		Logged(&Log),

		vec![
			DAG::OrderCheck.ID(),

			DAG::Codegen.ID(),

			DAG::Derivations.ID(),

			DAG::Provenance.ID(),

			DAG::Gate.ID(),
		],

		"the first pipeline run stops at the failing gate"
	);

	Log.clear();

	Gate_Passes = true;

	let Second =
		Pipeline::Run_Stages_With(Root, &Selected, Digests, |Node, _Root| {
			Log.push(Node.ID().to_string());

			Ok(Pipeline::Stage_Result::New(false, "ok"))
		})
		.expect("resumed pipeline");

	assert_eq!(
		Logged(&Log),

		vec![DAG::Gate.ID(), DAG::Implementation.ID()],

		"the resumed pipeline skips every completed stage before the gate"
	);

	assert_eq!(Second.Resumed().len(), 4);

	assert_eq!(Second.Ran().len(), 2);
}

#[test]
fn ChangedSemanticDigestInvalidatesOnlyTheAffectedStage() {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let mut Log: Vec<String> = Vec::new();

	Run_Stages(Root, Default_Digests, &mut Log, true).expect("cold run");

	assert_eq!(Log.len(), Stages().len(), "cold run executes every stage");

	// Input change on one stage reruns only that stage and explains
	// Input_Changed against the previous identity.
	let Changed = DAG::Derivations.ID();

	let Old = Default_Digests(Changed);

	let New = Stage_Digests(
		Changed,

		"input-v2",

		"owner-v1",

		"Maintain.Derivation.Catalog@1",

		&[],
	);

	Log.clear();

	Run_Stages(
		Root,

		|Key| if Key == Changed { New.clone() } else { Default_Digests(Key) },

		&mut Log,

		true,
	)
	.expect("input-changed run");

	assert_eq!(Logged(&Log), vec![Changed]);

	assert!(!Checkpoint::Is_Current(Root, Changed, &Old));

	assert_eq!(
		Checkpoint::Probe(Root, Changed, &Old).Why(),

		Why_Rebuilt::Input_Changed
	);

	assert!(Checkpoint::Is_Current(Root, Changed, &New));

	// Generator version change reruns only that stage with Generator_Changed.
	let Changed = DAG::Implementation.ID();

	let Old = Default_Digests(Changed);

	let New = Stage_Digests(
		Changed,

		"input-v1",

		"owner-v1",

		"Maintain.Implementation@2",

		&[],
	);

	Log.clear();

	Run_Stages(
		Root,

		|Key| if Key == Changed { New.clone() } else { Default_Digests(Key) },

		&mut Log,

		true,
	)
	.expect("generator-changed run");

	assert_eq!(Logged(&Log), vec![Changed]);

	assert_eq!(
		Checkpoint::Probe(Root, Changed, &Old).Why(),

		Why_Rebuilt::Generator_Changed
	);

	assert!(Checkpoint::Is_Current(Root, Changed, &New));

	// Configuration change reruns only that stage with Configuration_Changed.
	let Changed = DAG::Manual.ID();

	let Old = Default_Digests(Changed);

	let New = Stage_Digests(
		Changed,

		"input-v1",

		"owner-v1",

		"Maintain.Manual@2",

		&[("mode", "check")],
	);

	Log.clear();

	Run_Stages(
		Root,

		|Key| if Key == Changed { New.clone() } else { Default_Digests(Key) },

		&mut Log,

		true,
	)
	.expect("configuration-changed run");

	assert_eq!(Logged(&Log), vec![Changed]);

	assert_eq!(
		Checkpoint::Probe(Root, Changed, &Old).Why(),

		Why_Rebuilt::Configuration_Changed
	);

	assert!(Checkpoint::Is_Current(Root, Changed, &New));

	// Owner change folds into the input identity and reruns only that stage.
	let Changed = DAG::Codegen.ID();

	let Old = Default_Digests(Changed);

	let New = Stage_Digests(
		Changed,

		"input-v1",

		"owner-v2",

		"Maintain.Codegen.All@1",

		&[],
	);

	Log.clear();

	Run_Stages(
		Root,

		|Key| if Key == Changed { New.clone() } else { Default_Digests(Key) },

		&mut Log,

		true,
	)
	.expect("owner-changed run");

	assert_eq!(Logged(&Log), vec![Changed]);

	assert_eq!(
		Checkpoint::Probe(Root, Changed, &Old).Why(),

		Why_Rebuilt::Input_Changed
	);

	assert!(Checkpoint::Is_Current(Root, Changed, &New));
}

#[test]
fn SemanticIdentityIsStableAcrossFileMetadataChanges() {

	let _Serial = Serial::Fn();

	let Temp = Temp("identity");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let At = Root.join("Input.txt");

	std::fs::write(&At, b"alpha").expect("write input");

	let Before = Hosted::Digest::File::Fn(&At).expect("digest input");

	let Stage_Before = Stage_Digests(
		DAG::RestInspectFact.ID(),

		&Before,

		"owner-v1",

		"Rest.Fact.Stage@1",

		&[],
	);

	// Touching only the modification time keeps the content digest and the
	// semantic stage identity unchanged.
	let File =
		std::fs::OpenOptions::new().write(true).open(&At).expect("open input");

	File.set_modified(SystemTime::now() + Duration::from_secs(3600))
		.expect("touch input");

	drop(File);

	let Touched = Hosted::Digest::File::Fn(&At).expect("digest touched input");

	assert_eq!(
		Before, Touched,

		"a metadata-only change must not move the content digest"
	);

	let Stage_Touched = Stage_Digests(
		DAG::RestInspectFact.ID(),

		&Touched,

		"owner-v1",

		"Rest.Fact.Stage@1",

		&[],
	);

	assert_eq!(
		Stage_Before, Stage_Touched,

		"semantic identity must ignore mtime"
	);

	// Changing the bytes moves the digest even when the mtime is restored.
	std::fs::write(&At, b"bravo").expect("rewrite input");

	let Changed = Hosted::Digest::File::Fn(&At).expect("digest changed input");

	assert_ne!(
		Before, Changed,

		"a content change must move the content digest"
	);

	// The checkpoint identity is deterministic for the same semantic digests
	// and independent of any executable size, mtime or package version.
	let Digests = Default_Digests(DAG::Gate.ID());

	let First =
		Checkpoint::Identity(DAG::Gate.ID(), &Digests).expect("identity");

	let Second =
		Checkpoint::Identity(DAG::Gate.ID(), &Digests).expect("identity");

	assert_eq!(First, Second);

	assert_eq!(
		First,

		LibraryMaintain::Validate::Incremental::Identity_From_Digests(
			Checkpoint::Namespace,

			Checkpoint::Stage_ID,

			DAG::Gate.ID(),

			&Digests.Input,

			&Digests.Owner,

			&Digests.Generator,

			&Digests.Configuration,
		)
		.expect("shared identity"),

		"the checkpoint identity must be the shared verification identity"
	);

	assert_eq!(
		Checkpoint::Outcome_Digest(DAG::Gate.ID()),

		LibraryMaintain::Validate::Incremental::Outcome_Digest(
			Checkpoint::Stage_ID,

			DAG::Gate.ID(),
		)
	);

	assert_eq!(
		Checkpoint::Outcome_At(DAG::Gate.ID()),

		LibraryMaintain::Validate::Incremental::Outcome_At(
			Checkpoint::Stage_ID,

			DAG::Gate.ID(),
		)
	);
}

#[test]
fn DisabledCacheNeverSkipsOrRecords() {

	let _Serial = Serial::Fn();

	let Temp = Temp("disabled");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Key = DAG::RestInspectFact.ID();

	let Digests = Default_Digests(Key);

	assert!(Checkpoint::Record(Root, Key, &Digests));

	assert!(Checkpoint::Is_Current(Root, Key, &Digests));

	let _Disabled = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("0"));

	assert!(!Checkpoint::Is_Current(Root, Key, &Digests));

	assert_eq!(
		Checkpoint::Probe(Root, Key, &Digests).Cache(),

		Cache_Status::Uncached
	);

	let mut Ran = 0usize;

	let Resumed = Checkpoint::Resume_Or_Run(
		Root,

		Key,

		&Digests,

		|| -> Result<(), String> {
			Ran += 1;

			Ok(())
		},
	)
	.expect("disabled cache run");

	assert!(!Resumed, "a disabled cache must run the stage body");

	assert_eq!(Ran, 1);

	assert!(!Checkpoint::Record(Root, Key, &Digests));

	assert!(!Checkpoint::Is_Current(Root, Key, &Digests));
}

#[test]
fn AlteredOutcomeRowIsAMiss() {

	let _Serial = Serial::Fn();

	let Temp = Temp("tampered");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Key = DAG::Gate.ID();

	let Digests = Default_Digests(Key);

	assert!(Checkpoint::Record(Root, Key, &Digests));

	assert!(Checkpoint::Is_Current(Root, Key, &Digests));

	let Identity = Checkpoint::Identity(Key, &Digests).expect("identity");

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At: Checkpoint::Outcome_At(Key),

		Digest: String::from("0".repeat(64)),
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Checkpoint::Stage_ID,

		&Identity,

		&Output_Digest,

		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Hosted::Stage::Cache::Manager_Of(Root),

		Root,

		&Identity,

		&Marker
	));

	assert!(!Checkpoint::Is_Current(Root, Key, &Digests));

	assert_eq!(
		Checkpoint::Probe(Root, Key, &Digests).Why(),

		Why_Rebuilt::Output_Changed
	);
}

#[test]
fn StageGeneratorIdentitiesAreSemanticNotPackageVersion() {

	// Every remaining stage generator identity is a semantic constant bumped
	// only when stage behavior changes, never `env!("CARGO_PKG_VERSION")`.
	assert_eq!(::Manual::Run::Generator, "Maintain.Manual@2");

	assert_eq!(::TemplateCore::Stage::Generator, "Maintain.Template@2");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Digest::Version,

		"Maintain.Template.Profiles@1"
	);

	assert_eq!(
		LibraryMaintain::Documentation::Render::Crate::Generator,

		"Maintain.Documentation.Crate@1"
	);

	assert_eq!(
		LibraryMaintain::Documentation::Render::Item::Generator,

		"Maintain.Documentation.Item@1"
	);

	assert_eq!(
		LibraryMaintain::Build::Package::Stage::Generator,

		"Maintain.Package.Copy@1"
	);

	assert_eq!(LibraryMaintain::Gate::Stage::Version, "1");

	assert_eq!(
		LibraryMaintain::Gate::Stage::Generator(),

		format!("Maintain.Gate@1:{}", LibraryMaintain::Gate::Stage::Schema)
	);

	// The stage identities carry those semantic constants, so a package-version
	// bump alone leaves the cache key unchanged.
	let Template = ::TemplateCore::Stage::Identity("slot", "input");

	assert_eq!(Template.Generator, ::TemplateCore::Stage::Generator);

	let Gate = LibraryMaintain::Gate::Stage::Identity(
		"gate",

		"input",

		"configuration",
	);

	assert_eq!(Gate.Generator, LibraryMaintain::Gate::Stage::Generator());
}

#[test]
fn StageKeysAndOutcomeRowsAreSemantic() {

	let mut Keys: Vec<&str> = DAG::All().iter().map(|Each| Each.ID()).collect();

	let Count = Keys.len();

	Keys.sort_unstable();

	Keys.dedup();

	assert_eq!(Keys.len(), Count, "stage keys must be distinct");

	for Key in &Keys {
		assert!(!Key.is_empty());

		assert!(
			Key.bytes().all(|Each| {
				Each.is_ascii_lowercase()

					|| Each.is_ascii_digit()

					|| Each == b'-'
			}),

			"stage key `{Key}` must be a safe lowercase identifier"
		);

		let Outcome = Checkpoint::Outcome_At(Key);

		assert!(Outcome.ends_with("#Output"));

		assert!(Outcome.contains("Verification.Maintain.Regenerate."));

		let Digest = Checkpoint::Outcome_Digest(Key);

		assert_eq!(Digest.len(), 64);

		assert!(Digest.bytes().all(|Each| Each.is_ascii_hexdigit()));
	}

	assert_eq!(Checkpoint::Namespace, "maintain-regenerate");

	assert_eq!(
		LibraryMaintain::Validate::Incremental::Namespace_Of(
			Checkpoint::Stage_ID
		),

		Checkpoint::Namespace
	);

	assert_eq!(Checkpoint::Stage_ID, "Maintain.Regenerate");
}

#[test]
fn FullBypassRerunsRecordedStagesAndReportExposesJsonAndSavings() {

	let _Serial = Serial::Fn();

	let Temp = Temp("full-bypass");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Key = DAG::Gate.ID();

	let Digests = Default_Digests(Key);

	assert!(Checkpoint::Record(Root, Key, &Digests));

	let Digests_Fn = |_Root: &Path, Node: DAG| -> Option<Checkpoint::Digests> {
		Some(Default_Digests(Node.ID()))
	};

	let mut Log: Vec<String> = Vec::new();

	let Resumed = Pipeline::Run_Stages_With(
		Root,

		&[DAG::Gate],

		Digests_Fn,

		|Node, _Root| {
			Log.push(Node.ID().to_string());

			Ok(Pipeline::Stage_Result::New(true, "ran"))
		},
	)
	.expect("resume run");

	assert_eq!(Resumed.Stages[0].Status, Pipeline::Status::Resumed);

	assert!(!Resumed.Bypass);

	assert_eq!(Resumed.To_JSON()["bypass"], false);

	assert!(Log.is_empty(), "a current checkpoint must skip the body");

	let mut Log_Full: Vec<String> = Vec::new();

	let Full = Pipeline::Run_Stages_Full_With(
		Root,

		&[DAG::Gate],

		Digests_Fn,

		|Node, _Root| {
			Log_Full.push(Node.ID().to_string());

			Ok(Pipeline::Stage_Result::New(true, "full"))
		},
	)
	.expect("full run");

	assert_eq!(Full.Stages[0].Status, Pipeline::Status::Ran);

	assert!(Full.Bypass);

	assert_eq!(Log_Full, vec![Key], "full bypass must rerun the stage body");

	assert_eq!(Full.Stages[0].Cache, Some(Cache_Status::Uncached));

	assert_eq!(Full.Stages[0].Why, Some(Why_Rebuilt::Cache_Disabled));

	assert!(
		Checkpoint::Is_Current(Root, Key, &Digests),

		"full bypass must not overwrite the recorded checkpoint"
	);

	let Json = Full.To_JSON();

	assert_eq!(Json["passed"], true);

	assert_eq!(Json["bypass"], true);

	assert_eq!(Json["stages"][0]["id"], Key);

	assert_eq!(Json["stages"][0]["status"], "ran");

	assert_eq!(Json["stages"][0]["cache"], "uncached");

	assert_eq!(Json["stages"][0]["why"], "cache-disabled");

	assert_eq!(Json["savings"]["ran"], 1);

	assert_eq!(Json["savings"]["uncached"], 1);

	assert!(Json["impact"].is_null());

	assert!(Json["verification_prune"].is_null());

	assert!(Json["shard_provenance"].is_object());

	assert!(Json["certificate_outcomes"].is_object());

	let Jsonl = Full.To_JSONL();

	assert!(Jsonl.lines().any(|Line| Line.contains("\"kind\":\"stage\"")));

	assert!(Jsonl.lines().any(|Line| Line.contains("\"kind\":\"savings\"")));

	let Rows: Vec<serde_json::Value> = Jsonl
		.lines()
		.map(|Line| serde_json::from_str(Line).expect("pipeline jsonl line"))
		.collect();

	assert!(
		Rows.iter()
			.any(|Each| Each["kind"] == "savings" && Each["bypass"] == true)
	);

	assert_eq!(
		Rows.iter().filter(|Each| Each["kind"] == "shard-provenance").count(),

		1
	);

	assert_eq!(
		Rows.iter()
			.filter(|Each| Each["kind"] == "certificate-outcomes")
			.count(),

		1
	);

	assert!(Rows.iter().any(|Each| {
		Each["kind"] == "savings"
			&& Each["impact"].is_null()

			&& Each["verification_prune"].is_null()

			&& Each["shard_provenance"].is_object()

			&& Each["certificate_outcomes"].is_object()
	}));

	let Savings = Full.Cache_Savings();

	assert_eq!(Savings["stages"], 1);

	assert_eq!(Savings["ran"], 1);
}

use TestSupport::{Environment, Serial};
