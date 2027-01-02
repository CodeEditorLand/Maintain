//! # Scenario::Cache: shared pass-outcome cache for scenario runs
//!
//! ## Contract
//!
//! - Reuses the existing `Hosted::Stage::Cache` ledger under the same
//!   verification namespace and stage as Maintain's `Test::Impact` (namespace
//!   `maintain-test`, stage `Maintain.Test`, slot `scenario:<ID>`), with the
//!   same `land.verification-outcome/1` pass row shape, so
//!   `Validate::Incremental::Outcomes` and `Performance::Metrics` see scenario
//!   pass outcomes without a second cache, store kind or JSON artifact.
//! - `Identity(Land_Root, Definition, DryRun, Overrides)`: semantic identity
//!   from the canonical definition JSON digest, sorted overrides and any
//!   override-referenced existing file/directory tree digests, dry-run flag,
//!   adapter and configuration digest through
//!   `Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn`; no binary stamps,
//!   mtimes or host-specific values.
//! - `Run_Outcome(Land_Root, Definition, DryRun, Overrides, Body)`: probes a
//!   verified pass; a hit replays the cached report and artifacts and skips
//!   `Body`; a miss or uncached run calls `Body` and records only an internally
//!   consistent `PASS` verdict (report verdict and summary verdict both
//!   `PASS`). A hit also requires the marker's recorded `Stage` to equal
//!   `Scenario::Cache::Stage`; a tampered Stage is a miss. A failed verdict,
//!   failed summary verdict or `Err` is never recorded and always reruns.
//!   `Run_Outcome_With(..., Bypass, Body)` is the same with an explicit
//!   Full/Release cache bypass that records nothing and reports
//!   `Uncached`/`Always_Run`.
//! - `Is_Negative_Control(Definition)`: a scenario whose ID contains
//!   `negative-control` or that declares any step with `Expect = fail`/`skip`
//!   bypasses the cache and always executes; `DryRun` runs also bypass it.
//! - `Encode`/`Decode`: the cached report and artifacts are one canonical JSON
//!   payload stored as a verified content-addressed object
//!   (`Hosted::Stage::Cache::Store_Object`/`Read_Object`); a corrupt or missing
//!   object is a miss. `Decode_Current(Name, Bytes)` is the replay and ledger
//!   predicate: a payload is current only when it decodes, carries the
//!   canonical report schema, has a PASS verdict and PASS summary verdict whose
//!   summary equals `Summary::Summarize(results)`, and has a report scenario
//!   reference matching the slot's `scenario:<ID>` name; non-pass, mismatched,
//!   inconsistent, malformed or missing payloads are a miss and re-execute.
//!   Report writing and artifact emission in `Scenario::Command` stay identical
//!   on a hit because the full `Runner::RunResult::Struct` is replayed.
//! - `Owner` and stage telemetry: `Runner::Entry::Run::Fn` records one
//!   `Maintain.Test` `Hosted::Stage::Record` per scenario run with cache
//!   status, why-rebuilt, wall time, success and digests so
//!   `Performance::Metrics` verification rows include scenario outcomes.
//! - `Active_Names(Land_Root) -> Vec<String>`: the manifest of active scenario
//!   cache slots (`scenario:<ID>`): every built-in identifier from
//!   `Scenario::Builtin::Identifiers()` plus every `.toml` scenario definition
//!   under `Repository_Directories` parsed through `Schema::Parse`, sorted and
//!   deduplicated. A deleted definition is omitted, so its pass row becomes a
//!   removed scenario for the shared ledger GC.
//! - `Removed(Name, Active) -> bool`: true only for a `scenario:<ID>` slot name
//!   absent from the active manifest; `Test::Cache` maintenance uses it as the
//!   dead-row predicate for removed scenarios without touching test-suite slots
//!   or the current ad-hoc scenario run.
//!
//! ## Limits
//!
//! - Only overrides that name existing files/directories are digested; a
//!   scenario whose external state is not named in its definition or overrides
//!   is cached by definition/config only (advisory local state, the same trust
//!   model as the shared stage cache).
//! - A cached payload whose report/artifacts object is corrupt, missing,
//!   non-passing or names a foreign scenario is a miss and re-executes the
//!   scenario (`Decode_Current`).

/// Shared verification outcome schema tag (owned by
/// `Hosted::Stage::Cache::Verification`).
pub const Schema: &str = Hosted::Stage::Cache::Verification::Schema;

/// Verification stage shared with Maintain's test outcomes.
pub const Stage: &str = "Maintain.Test";

/// Verification namespace shared with Maintain's test outcomes.
pub const Namespace: &str = "maintain-test";

/// Source owner path recorded in stage telemetry.
pub const Owner: &str = "Element/Maintain/Scenario/Source/Cache.rs";

/// Repository directories whose `.toml` files are manifest scenario
/// definitions.
pub const Repository_Directories: &[&str] =
	&["Element/Maintain/Configuration/Source/Performance/Scenario"];

/// Active manifest scenario slot names (`scenario:<ID>`) for `Land_Root`:
/// built-in identifiers plus repository scenario TOML definitions parsed
/// through `Schema::Parse`, sorted and deduplicated. A deleted definition is
/// omitted so its pass row is pruned by the shared verification ledger GC.
pub fn Active_Names(Land_Root: &std::path::Path) -> Vec<String> {
	let mut Names: Vec<String> = super::Builtin::Identifiers()
		.into_iter()
		.map(|ID| format!("scenario:{ID}"))
		.collect();

	for Directory in Repository_Directories {
		let Ok(Entries) = std::fs::read_dir(Land_Root.join(Directory)) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.extension().and_then(|Each| Each.to_str()) != Some("toml") {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&Path) else {
				continue;
			};

			let Ok(Definition) = super::Schema::Parse(&Text) else {
				continue;
			};

			Names.push(Name_Of(&Definition));
		}
	}

	Names.sort();

	Names.dedup();

	Names
}

/// Whether `Name` is a `scenario:<ID>` slot absent from the active manifest;
/// non-scenario slot names and an empty manifest are never reported as removed.
pub fn Removed(Name: &str, Active: &[String]) -> bool {
	!Active.is_empty()
		&& Name.starts_with("scenario:")
		&& !Active.iter().any(|Each| Each == Name)
}

/// The cache slot name of one scenario definition.
pub fn Name_Of(Definition: &super::Model::Definition) -> String {
	format!("scenario:{}", Definition.ID)
}

/// Virtual pass-outcome row location for one scenario slot.
pub fn Outcome_At(Name: &str) -> String {
	Hosted::Stage::Cache::Verification::Outcome_At(Stage, Name)
}

/// Canonical pass-outcome digest for one scenario slot.
pub fn Outcome_Digest(Name: &str) -> String {
	Hosted::Stage::Cache::Verification::Outcome_Digest(Stage, Name)
}

/// The single virtual pass-outcome row for one scenario slot.
pub fn Pass_Output(Name: &str) -> Hosted::Stage::Cache::Output {
	Hosted::Stage::Cache::Verification::Pass_Output(Stage, Name)
}

/// Virtual cached report/artifacts row location for one scenario slot.
pub fn Report_At(Name: &str) -> String {
	Hosted::Derivation::Output_Identity_At(&format!("ScenarioReport.{Name}"))
}

/// Whether a scenario is a negative control that must always execute uncached.
pub fn Is_Negative_Control(Definition: &super::Model::Definition) -> bool {
	Definition.ID.contains("negative-control")
		|| Definition.Steps.iter().any(|Step| {
			matches!(Step.Expect.as_deref(), Some("fail") | Some("skip"))
		})
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Payload {
	Report: super::Report::Report,

	Artifacts: bbtree::unsync::BBTreeMap<String, serde_json::Value>,
}

/// Encode one run result canonically for content-addressed replay.
pub fn Encode(Result: &super::Runner::RunResult::Struct) -> Vec<u8> {
	serde_json::to_vec(&Payload {
		Report: Result.Report.clone(),

		Artifacts: Result.Artifacts.clone(),
	})
	.unwrap_or_default()
}

/// Decode one cached run result; `None` when the payload is malformed.
pub fn Decode(Bytes: &[u8]) -> Option<super::Runner::RunResult::Struct> {
	let Payload: Payload = serde_json::from_slice(Bytes).ok()?;

	Some(super::Runner::RunResult::Struct {
		Report: Payload.Report,

		Artifacts: Payload.Artifacts,
	})
}

/// Whether one scenario report is an internally consistent PASS: its report
/// schema is the canonical `land.scenario-runner.report/1`, its verdict and
/// summary verdict both agree on PASS, and its summary equals the single
/// `Summary::Summarize` count of its recorded results. Only such reports are
/// recorded or replayed from the shared verification cache.
fn Passes(Report: &super::Report::Report) -> bool {
	Report.Schema == super::Model::REPORT_SCHEMA
		&& Report.Verdict == super::Report::Verdict::Pass
		&& Report.Summary.Verdict() == super::Report::Verdict::Pass
		&& Report.Summary == super::Report::Summary::Summarize(&Report.Results)
}

/// Decode one cached run result for slot `Name` and return it only when it is
/// a current passing outcome for that scenario: the payload decodes, carries
/// the canonical report schema, `Passes` holds (verdict and summary verdict
/// PASS with summary equal to `Summary::Summarize(results)`), and the report's
/// scenario reference names the slot's `scenario:<ID>`. Non-pass,
/// inconsistent, foreign-scenario, malformed or missing payloads return `None`
/// so replay and the verification ledger re-execute/heal them.
pub fn Decode_Current(
	Name: &str,

	Bytes: &[u8],
) -> Option<super::Runner::RunResult::Struct> {
	let ID = Name.strip_prefix("scenario:")?;

	let Each = Decode(Bytes)?;

	if !Passes(&Each.Report)
		|| !Each
			.Report
			.Scenario
			.as_ref()
			.is_some_and(|Scenario| Scenario.ID.as_str() == ID)
	{
		return None;
	}

	Some(Each)
}

fn Override_Digest(Land_Root: &std::path::Path, Value: &str) -> Option<String> {
	let Candidate = std::path::Path::new(Value);

	let At = match Candidate.is_absolute() {
		true => Candidate.to_path_buf(),

		false => Land_Root.join(Candidate),
	};

	if At.is_file() {
		Hosted::Digest::Tree::File(&At)
			.ok()
			.map(|(Sha, Bytes)| format!("file:{Sha}:{Bytes}"))
	} else if At.is_dir() {
		Hosted::Digest::Tree::Directory(&At)
			.ok()
			.map(|(Sha, Bytes)| format!("dir:{Sha}:{Bytes}"))
	} else {
		None
	}
}

/// Build the semantic cache identity and input digest of one scenario run.
pub fn Identity(
	Land_Root: &std::path::Path,

	Definition: &super::Model::Definition,

	DryRun: bool,

	Overrides: &bbtree::unsync::BBTreeMap<String, String>,
) -> Result<(Hosted::Stage::Cache::Identity, String), String> {
	let Name = Name_Of(Definition);

	let Definition_Bytes = serde_json::to_vec(Definition)
		.map_err(|Error| format!("scenario definition JSON: {Error}"))?;

	let Definition_Digest = Hosted::Digest::Bytes::Fn(&Definition_Bytes);

	let mut Parts: Vec<String> = vec![
		String::from("land.scenario-input/1"),
		Schema.to_string(),
		Definition_Digest,
		format!("dry_run={DryRun}"),
		format!("adapter={}", Definition.Adapter),
	];

	for (Key, Value) in Overrides {
		Parts.push(format!("override:{Key}={Value}"));

		if let Some(Digest) = Override_Digest(Land_Root, Value) {
			Parts.push(format!("override-digest:{Key}={Digest}"));
		}
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Input = Hosted::Stage::Digest_Parts(&Refs);

	let Owner_Digest = Hosted::Stage::Digest_Parts(&[
		"land.scenario-owner/1",
		Schema,
		"scenario-runner",
	]);

	let Generator = Hosted::Stage::Digest_Parts(&[
		"land.scenario-generator/1",
		Schema,
		Stage,
		Name.as_str(),
		Definition.Adapter.as_str(),
	]);

	let Dry = match DryRun {
		true => "true",

		false => "false",
	};

	let Configuration = Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
		("stage", Stage),
		("schema", Schema),
		("name", Name.as_str()),
		("dry_run", Dry),
		("adapter", Definition.Adapter.as_str()),
	]);

	let Combined = Hosted::Stage::Digest_Parts(&[
		"land.verification-identity/1",
		Schema,
		Input.as_str(),
		Owner_Digest.as_str(),
	]);

	let Identity =
		Hosted::Stage::Cache::Identity::New(Namespace, &Name, &Generator)
			.With_Input(&Combined)
			.With_Configuration(&Configuration);

	if !Identity.Valid() {
		return Err(format!("invalid scenario cache identity for {Name}"));
	}

	Ok((Identity, Input))
}

/// Result of probing, running and recording one scenario outcome.
#[derive(Clone)]
pub struct Verdict {
	/// Scenario result (a cache hit replays a prior pass).
	pub Result: Result<super::Runner::RunResult::Struct, String>,

	/// Cache outcome (`Hit`, `Miss` or `Uncached`).
	pub Cache: Hosted::Stage::Cache_Status,

	/// Why the scenario ran or its outcome was reused.
	pub Why: Hosted::Stage::Why_Rebuilt,

	/// Input digest of the identity, when one was built.
	pub Input_Digest: Option<String>,

	/// Canonical pass-outcome digest, when the scenario passed.
	pub Output_Digest: Option<String>,

	/// Whether this run wrote a pass marker.
	pub Recorded: bool,
}

fn Probe_Decision(
	Land_Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Name: &str,
) -> (
	Option<super::Runner::RunResult::Struct>,
	Hosted::Stage::Cache_Status,
	Hosted::Stage::Why_Rebuilt,
) {
	let Manager = Hosted::Stage::Cache::Manager_Of(Land_Root);

	let Expected = Pass_Output(Name);

	let Report_Row = Report_At(Name);

	let Decision = Hosted::Stage::Cache::Probe(&Manager, Identity, |Outputs| {
		if Outputs.len() == 2
			&& Outputs[0].At == Expected.At
			&& Outputs[0].Digest == Expected.Digest
			&& Outputs[1].At == Report_Row
			&& !Outputs[1].Digest.is_empty()
		{
			Hosted::Stage::Cache::Output_State::Current
		} else if Outputs.is_empty() {
			Hosted::Stage::Cache::Output_State::Missing
		} else {
			Hosted::Stage::Cache::Output_State::Changed
		}
	});

	if Decision.Is_Hit() {
		if let Some(Marker) = Decision.Marker() {
			if Marker.Stage == Stage {
				if let Some(Report_Output) = Marker.Outputs.get(1) {
					if let Some(Bytes) = Hosted::Stage::Cache::Read_Object(
						&Manager,
						&Report_Output.Digest,
					) {
						if Hosted::Digest::Bytes::Fn(&Bytes)
							== Report_Output.Digest
						{
							if let Some(Cached) = Decode_Current(Name, &Bytes) {
								return (
									Some(Cached),
									Hosted::Stage::Cache_Status::Hit,
									Hosted::Stage::Why_Rebuilt::Current,
								);
							}
						}
					}
				}
			}
		}

		return (
			None,
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Output_Changed,
		);
	}

	(None, Decision.Cache(), Decision.Why())
}

/// Record one passing scenario result in the shared stage cache.
pub fn Record(
	Land_Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Name: &str,

	Result: &super::Runner::RunResult::Struct,
) -> bool {
	if !Passes(&Result.Report) {
		return false;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Land_Root);

	let Bytes = Encode(Result);

	if Bytes.is_empty() {
		return false;
	}

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	if !Hosted::Stage::Cache::Store_Object(&Manager, &Digest, &Bytes) {
		return false;
	}

	let Outputs = vec![
		Pass_Output(Name),
		Hosted::Stage::Cache::Output { At: Report_At(Name), Digest },
	];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Stage,
		Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record(&Manager, Land_Root, Identity, &Marker)
}

/// Probe, run and record one scenario outcome through the shared pass cache.
pub fn Run_Outcome<F>(
	Land_Root: &std::path::Path,

	Definition: &super::Model::Definition,

	DryRun: bool,

	Overrides: &bbtree::unsync::BBTreeMap<String, String>,

	Body: F,
) -> Verdict
where
	F: FnOnce() -> Result<super::Runner::RunResult::Struct, String>, {
	Run_Outcome_With(Land_Root, Definition, DryRun, Overrides, false, Body)
}

/// `Run_Outcome` with an explicit cache bypass for Full/Release runs and
/// callers that must execute the scenario uncached; a bypassed run records no
/// pass marker and reports `Uncached`/`Always_Run`.
pub fn Run_Outcome_With<F>(
	Land_Root: &std::path::Path,

	Definition: &super::Model::Definition,

	DryRun: bool,

	Overrides: &bbtree::unsync::BBTreeMap<String, String>,

	Bypass: bool,

	Body: F,
) -> Verdict
where
	F: FnOnce() -> Result<super::Runner::RunResult::Struct, String>, {
	let Name = Name_Of(Definition);

	let Cacheable = !Bypass && !DryRun && !Is_Negative_Control(Definition);

	if Cacheable {
		if let Ok((Identity, Input)) =
			Identity(Land_Root, Definition, DryRun, Overrides)
		{
			let (Cached, Cache, Why) =
				Probe_Decision(Land_Root, &Identity, &Name);

			if let Some(Cached) = Cached {
				return Verdict {
					Result: Ok(Cached),

					Cache,

					Why,

					Input_Digest: Some(Input),

					Output_Digest: Some(Outcome_Digest(&Name)),

					Recorded: false,
				};
			}

			let Result = Body();

			let Passed = match &Result {
				Ok(Each) => Passes(&Each.Report),

				Err(_) => false,
			};

			let Recorded = match (&Result, Passed) {
				(Ok(Each), true) => Record(Land_Root, &Identity, &Name, Each),

				_ => false,
			};

			let Output_Digest = match Passed {
				true => Some(Outcome_Digest(&Name)),

				false => None,
			};

			return Verdict {
				Result,

				Cache,

				Why,

				Input_Digest: Some(Input),

				Output_Digest,

				Recorded,
			};
		}
	}

	let Disabled = Cacheable && !Hosted::Cache::Enabled::Fn();

	let Result = Body();

	let Passed = match &Result {
		Ok(Each) => Passes(&Each.Report),

		Err(_) => false,
	};

	let Output_Digest = match Passed {
		true => Some(Outcome_Digest(&Name)),

		false => None,
	};

	Verdict {
		Result,

		Cache: Hosted::Stage::Cache_Status::Uncached,

		Why: match Disabled {
			true => Hosted::Stage::Why_Rebuilt::Cache_Disabled,

			false => Hosted::Stage::Why_Rebuilt::Always_Run,
		},

		Input_Digest: None,

		Output_Digest,

		Recorded: false,
	}
}

#[cfg(test)]
mod Test {
	use std::path::PathBuf;

	use super::*;
	use crate::{Model, Report, Runner};

	fn Temp(Label: &str) -> PathBuf {
		static NEXT: std::sync::atomic::AtomicUsize =
			std::sync::atomic::AtomicUsize::new(0);

		let Root = TestSupport::Scratch::Dir::Fn(
			"land-scenario-cache",
			&format!(
				"{Label}-{}",
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			),
		);

		std::fs::create_dir_all(Root.join("Target")).expect("create temp root");

		Root
	}

	fn Definition(ID: &str) -> Model::Definition {
		Model::Definition {
			Schema: String::new(),

			ID: ID.to_string(),

			Title: None,

			Adapter: String::from("selftest"),

			Description: None,

			Metadata: bbtree::unsync::BBTreeMap::new(),

			Steps: Vec::new(),
		}
	}

	fn Result_With(
		Definition: &Model::Definition,

		Verdict: Report::Verdict,
	) -> Runner::RunResult::Struct {
		let mut Report =
			Report::Create(Definition, bbtree::unsync::BBTreeMap::new());

		Report.Verdict = Verdict;

		Runner::RunResult::Struct {
			Report,

			Artifacts: bbtree::unsync::BBTreeMap::new(),
		}
	}

	#[test]
	fn Identity_Is_Semantic_And_Changes_With_Definition_Overrides_And_Path_Digests()
	 {
		let _Serial = TestSupport::Serial::Fn();

		let Root = Temp("identity");

		std::fs::create_dir_all(Root.join("Fixture")).expect("fixture dir");

		std::fs::write(Root.join("Fixture/input.txt"), "one")
			.expect("fixture file");

		let Overrides = bbtree::unsync::BBTreeMap::new();

		let Definition = Definition("selftest-cache");

		let (First, Input) =
			Identity(&Root, &Definition, false, &Overrides).expect("identity");

		let (Second, Input_Again) =
			Identity(&Root, &Definition, false, &Overrides)
				.expect("identity again");

		assert_eq!(First, Second);

		assert_eq!(Input, Input_Again);

		let mut Changed = Definition.clone();

		Changed.Metadata.insert(String::from("key"), String::from("value"));

		let (Definition_Changed, Input_Definition) =
			Identity(&Root, &Changed, false, &Overrides).expect("changed");

		assert_ne!(First, Definition_Changed);

		assert_ne!(Input, Input_Definition);

		let (Dry, Input_Dry) =
			Identity(&Root, &Definition, true, &Overrides).expect("dry");

		assert_ne!(First, Dry);

		assert_ne!(Input, Input_Dry);

		let mut With_Override = bbtree::unsync::BBTreeMap::new();

		With_Override
			.insert(String::from("package_directory"), String::from("Fixture"));

		let (Override_Identity, Input_Override) =
			Identity(&Root, &Definition, false, &With_Override)
				.expect("override");

		assert_ne!(First, Override_Identity);

		assert!(
			Input_Override.contains("override-digest:package_directory=dir:")
		);

		std::fs::write(Root.join("Fixture/input.txt"), "two")
			.expect("fixture change");

		let (Path_Changed, Input_Path) =
			Identity(&Root, &Definition, false, &With_Override)
				.expect("path change");

		assert_ne!(Override_Identity, Path_Changed);

		assert_ne!(Input_Override, Input_Path);

		TestSupport::Scratch::Clean::Fn(&Root);
	}

	#[test]
	fn Negative_Controls_And_Failures_Never_Cache_And_Pass_Replays_And_Invalidates()
	 {
		let _Serial = TestSupport::Serial::Fn();

		let Root = Temp("outcome");

		let _Guard = TestSupport::Environment::Cache::Fn(&Root, true);

		let Overrides = bbtree::unsync::BBTreeMap::new();

		let Definition = Definition("selftest-cache");

		let Calls = std::cell::Cell::new(0usize);

		let Failed = Run_Outcome(&Root, &Definition, false, &Overrides, || {
			Calls.set(Calls.get() + 1);

			Ok(Result_With(&Definition, Report::Verdict::Fail))
		});

		assert_eq!(Calls.get(), 1);

		assert!(Failed.Result.is_ok());

		assert!(!Failed.Recorded);

		assert!(Failed.Output_Digest.is_none());

		let Retry = Run_Outcome(&Root, &Definition, false, &Overrides, || {
			Calls.set(Calls.get() + 1);

			Ok(Result_With(&Definition, Report::Verdict::Pass))
		});

		assert_eq!(Calls.get(), 2);

		assert!(Retry.Recorded);

		let Cached = Run_Outcome(&Root, &Definition, false, &Overrides, || {
			Calls.set(Calls.get() + 1);

			Err(String::from("must not run"))
		});

		assert_eq!(Calls.get(), 2);

		assert!(matches!(Cached.Cache, Hosted::Stage::Cache_Status::Hit));

		assert!(Cached.Result.is_ok());

		let mut Changed = Definition.clone();

		Changed.Metadata.insert(String::from("v"), String::from("2"));

		let Invalidated =
			Run_Outcome(&Root, &Changed, false, &Overrides, || {
				Calls.set(Calls.get() + 1);

				Ok(Result_With(&Changed, Report::Verdict::Pass))
			});

		assert_eq!(Calls.get(), 3);

		assert!(Invalidated.Recorded);

		let Dry = Run_Outcome(&Root, &Definition, true, &Overrides, || {
			Calls.set(Calls.get() + 1);

			Ok(Result_With(&Definition, Report::Verdict::Pass))
		});

		assert_eq!(Calls.get(), 4);

		assert!(!Dry.Recorded);

		assert!(matches!(Dry.Cache, Hosted::Stage::Cache_Status::Uncached));

		let mut Negative = Definition.clone();

		Negative.ID = String::from("runner-negative-control");

		assert!(Is_Negative_Control(&Negative));

		let Negative_Run =
			Run_Outcome(&Root, &Negative, false, &Overrides, || {
				Calls.set(Calls.get() + 1);

				Ok(Result_With(&Negative, Report::Verdict::Pass))
			});

		assert_eq!(Calls.get(), 5);

		assert!(!Negative_Run.Recorded);

		let Negative_Again =
			Run_Outcome(&Root, &Negative, false, &Overrides, || {
				Calls.set(Calls.get() + 1);

				Ok(Result_With(&Negative, Report::Verdict::Pass))
			});

		assert_eq!(Calls.get(), 6);

		assert!(!Negative_Again.Recorded);

		TestSupport::Scratch::Clean::Fn(&Root);
	}

	#[test]
	fn Decode_Current_Rejects_NonPass_ForeignScenario_And_Malformed_Payloads() {
		let _Serial = TestSupport::Serial::Fn();

		let Definition = Definition("selftest-cache");

		let Valid = Result_With(&Definition, Report::Verdict::Pass);

		let Valid_Bytes = Encode(&Valid);

		let Decoded = Decode_Current("scenario:selftest-cache", &Valid_Bytes)
			.expect("current passing scenario payload");

		assert_eq!(Decoded.Report.Verdict, Report::Verdict::Pass);

		assert!(
			Decode_Current("scenario:other-scenario", &Valid_Bytes).is_none()
		);

		let Failed_Bytes =
			Encode(&Result_With(&Definition, Report::Verdict::Fail));

		assert!(
			Decode_Current("scenario:selftest-cache", &Failed_Bytes).is_none()
		);

		let mut Foreign = Result_With(&Definition, Report::Verdict::Pass);

		Foreign.Report.Scenario = Some(Report::Scenario_Reference {
			Schema: Definition.Schema.clone(),

			ID: String::from("foreign-scenario"),

			Title: String::new(),

			Adapter: Definition.Adapter.clone(),
		});

		assert!(
			Decode_Current("scenario:selftest-cache", &Encode(&Foreign))
				.is_none()
		);

		let mut Inconsistent = Result_With(&Definition, Report::Verdict::Pass);

		Inconsistent.Report.Summary.Failed = 1;

		assert!(
			Decode_Current("scenario:selftest-cache", &Encode(&Inconsistent))
				.is_none()
		);

		let mut Failed_Result = Result_With(&Definition, Report::Verdict::Pass);

		Failed_Result.Report.Results.push(Report::Step_Result {
			ID: String::from("failed-step"),

			Area: None,

			Title: String::new(),

			Status: Model::Status::Fail,

			Duration_Milliseconds: 0,

			Detail: None,

			Error: None,
		});

		assert!(
			Decode_Current("scenario:selftest-cache", &Encode(&Failed_Result))
				.is_none()
		);

		let mut Wrong_Schema = Result_With(&Definition, Report::Verdict::Pass);

		Wrong_Schema.Report.Schema = String::from("wrong-report-schema");

		assert!(
			Decode_Current("scenario:selftest-cache", &Encode(&Wrong_Schema))
				.is_none()
		);

		assert!(Decode_Current("not-a-scenario", &Valid_Bytes).is_none());

		assert!(
			Decode_Current("scenario:selftest-cache", b"not json").is_none()
		);
	}

	#[test]
	fn Active_Names_Enumerate_Builtins_And_Repository_Definitions() {
		let _Serial = TestSupport::Serial::Fn();

		let Root = Temp("active");

		let Initial = Active_Names(&Root);

		assert!(Initial.iter().any(|Each| Each == "scenario:runner-selftest"));

		assert!(
			Initial
				.iter()
				.any(|Each| Each == "scenario:runner-negative-control")
		);

		assert!(!Initial.iter().any(|Each| Each == "scenario:repo-scenario"));

		assert!(
			!Initial.iter().any(|Each| Each == "scenario:performance-startup")
		);

		let Directory = Root.join(Repository_Directories[0]);

		std::fs::create_dir_all(&Directory).expect("scenario directory");

		let Path = Directory.join("Repo.toml");

		std::fs::write(
			&Path,

			"Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
		)
		.expect("write scenario definition");

		let With_Repo = Active_Names(&Root);

		assert!(With_Repo.iter().any(|Each| Each == "scenario:repo-scenario"));

		assert!(!Removed("scenario:repo-scenario", &With_Repo));

		assert!(!Removed("scenario:runner-selftest", &With_Repo));

		assert!(Removed("scenario:removed-builtin", &With_Repo));

		assert!(!Removed("scenario:removed-builtin", &[]));

		assert!(!Removed("ts:Element/Common/Source/A.ts", &With_Repo));

		std::fs::remove_file(&Path).expect("remove scenario definition");

		let After = Active_Names(&Root);

		assert!(!After.iter().any(|Each| Each == "scenario:repo-scenario"));

		assert!(Removed("scenario:repo-scenario", &After));

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

// Canonical ScenarioVerdict Container kind (`Body = Verdict`).
Carrier::Define_Container_Kind!(
	VerdictKind,
	"ScenarioVerdict",
	Verdict,
	Columns =
		["Result", "Cache", "Why", "Input_Digest", "Output_Digest", "Recorded"]
);

/// Canonical Container row for one Verdict.
pub type VerdictContainer = Carrier::Row<VerdictKind>;

impl Verdict {
	/// Wraps this Verdict row as one canonical Container row.
	pub fn As_Container(&self) -> VerdictContainer {
		VerdictContainer::From_Body(
			format!("ScenarioVerdict:{}", self.Recorded),
			self.clone(),
		)
	}
}
