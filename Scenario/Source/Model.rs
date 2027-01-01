//! # Scenario::Model: the typed declarative scenario document
//!
//! ## Contract
//!
//! - `Definition`: the closed scenario document a TOML file or a built-in
//!   definition parses into: `Schema` (`land.scenario-runner.scenario/1`),
//!   `ID`, `Title`, `Adapter`, `Description`, `Metadata` and at least one
//!   `Step`.
//! - `Step`: one declared step with a unique `ID`, optional `Area`/`Title`, a
//!   typed `Action` and the string `Arguments` the action consumes.
//! - `Action`: the closed set of runner actions. Every action is executed by
//!   `Scenario::Runner`; a scenario cannot smuggle an arbitrary command through
//!   the schema.
//! - `Status`: the report status vocabulary `PASS`, `FAIL`, `WARN`, `SKIP`,
//!   `ERROR` shared with the external Node report schema.
//! - `Normalize`: fills `Title` from `ID` when absent so reports never carry an
//!   empty title.
//! - `MUST` keep the wire spelling of every status and schema identifier equal
//!   to the external `land.scenario-runner.report/1` contract.
//!
//! ## Limits
//!
//! - Holds no executable payload: a scenario is data only; the runner owns
//!   every side effect and every adapter.

/// Schema identifier of one scenario document.
pub const SCENARIO_SCHEMA: &str = "land.scenario-runner.scenario/1";

/// Schema identifier of one scenario report.
pub const REPORT_SCHEMA: &str = "land.scenario-runner.report/1";

/// Version of the runner recorded in every report.
pub const RUNNER_VERSION: &str = "1.0.0";

/// Schema identifier of the emitted scenario JSON Schema artifact.
pub const SCHEMA_ARTIFACT: &str = "land.scenario-runner.schema/1";

/// Report status vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {

	/// The step met its expectation.
	#[serde(rename = "PASS")]
	Pass,

	/// The step ran and did not meet its expectation.
	#[serde(rename = "FAIL")]
	Fail,

	/// The step ran and reported an advisory finding.
	#[serde(rename = "WARN")]
	Warn,

	/// The step was not applicable and did not run.
	#[serde(rename = "SKIP")]
	Skip,

	/// The step could not run because an adapter or the environment failed.
	#[serde(rename = "ERROR")]
	Error,
}

impl Status {

	/// The report spelling of this status.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Pass => "PASS",

			Self::Fail => "FAIL",

			Self::Warn => "WARN",

			Self::Skip => "SKIP",

			Self::Error => "ERROR",
		}
	}

	/// Parses a report status spelling; unknown text is refused.
	pub fn Parse(Text: &str) -> Option<Self> {
		match Text {
			"PASS" => Some(Self::Pass),

			"FAIL" => Some(Self::Fail),

			"WARN" => Some(Self::Warn),

			"SKIP" => Some(Self::Skip),

			"ERROR" => Some(Self::Error),

			_ => None,
		}
	}
}

/// One typed runner action.
#[derive(
	Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum Action {
	/// Record the `Text` argument as the step detail.
	#[default]
	#[serde(rename = "note")]
	Note,

	/// Compare `Left` and `Right` arguments; pass when equal.
	#[serde(rename = "assert-equal")]
	AssertEqual,

	/// Evaluate the typed `Assertion` rules against one JSON observation
	/// (`actual` inline JSON or a previously captured named `observation`).
	#[serde(rename = "assert")]
	Assert,

	/// Evaluate the shared `Conformance` invariant set against captured
	/// observations and optional inline `actual` JSON.
	#[serde(rename = "conformance-assert")]
	ConformanceAssert,

	/// Evaluate one named read-only CDP observer expression and optionally
	/// assert typed rules over the returned observation.
	#[serde(rename = "observe")]
	Observe,

	/// Send one raw payload to the DebugREPL and expect `Expect` in the raw
	/// reply.
	#[serde(rename = "repl-request")]
	ReplRequest,

	/// Evaluate `JavaScript` through the DebugREPL eval form.
	#[serde(rename = "repl-evaluate")]
	ReplEvaluate,

	/// Evaluate `Expression` over CDP `Runtime.evaluate`.
	#[serde(rename = "cdp-evaluate")]
	CDPEvaluate,

	/// Execute one workbench command through the DebugREPL `ui` form (CDP
	/// fallback), optionally resolving an SCM resource state from
	/// `__CEL_SERVICES__.SCM` or a workspace-relative file URI.
	#[serde(rename = "workbench-command")]
	WorkbenchCommand,

	/// Fetch `URL` over HTTP and record status and a bounded body sample.
	#[serde(rename = "http-get")]
	HTTPGet,

	/// Locate the current extension-host log through the run pointer.
	#[serde(rename = "log-locate")]
	LogLocate,

	/// Parse and analyze the extension-host log, optionally asserting the
	/// error and failure counts.
	#[serde(rename = "log-analyze")]
	LogAnalyze,

	/// Run one bounded one-shot command through `Hosted::Process`.
	#[serde(rename = "process-run")]
	ProcessRun,

	/// Launch one owned long-lived process under a
	/// `Hosted::Platform::Process` lease.
	#[serde(rename = "process-launch")]
	ProcessLaunch,

	/// Launch the packaged Mountain app for the run: lease ports, spawn
	/// `<package>/app/Mountain.exe`, wait for DebugREPL and CDP and record the
	/// PID, executable SHA-256, workspace and extension root.
	#[serde(rename = "packaged-launch")]
	PackagedLaunch,

	/// Run the Rest-staged upstream extension-host suites: read the manifest
	/// `extensions.suites` launch rows, start the packaged app once per suite
	/// with the row's `Mountain Open` argv and record each test runner exit
	/// code.
	#[serde(rename = "extension-suite")]
	ExtensionSuite,

	/// Create one isolated workspace fixture and register it for cleanup.
	#[serde(rename = "fixture-workspace")]
	FixtureWorkspace,

	/// Snapshot the real extension directory and stage the run-scoped
	/// conformance test extension into the Lodge snapshot root.
	#[serde(rename = "extension-fixture")]
	ExtensionFixture,

	/// Create one isolated Git repository fixture (baseline commit, modified,
	/// untracked and optional staged file) and register it for cleanup.
	#[serde(rename = "git-fixture")]
	GitFixture,

	/// Read raw Git ground truth for a named Git fixture into a named
	/// observation.
	#[serde(rename = "git-observe")]
	GitObserve,

	/// Stage the given relative paths in a named Git fixture, then observe.
	#[serde(rename = "git-stage")]
	GitStage,

	/// Unstage the given relative paths in a named Git fixture, then observe.
	#[serde(rename = "git-unstage")]
	GitUnstage,

	/// Compose the package, launch and extension observations and evaluate the
	/// shared `ProductionParity::Binding` gate.
	#[serde(rename = "package-binding")]
	PackageBinding,

	/// Read the `Hosted::Diagnostic` process registry snapshot into a named
	/// observation (counters by code, recent records).
	#[serde(rename = "diagnostics")]
	Diagnostics,

	/// Build and validate the production-parity launch environment.
	#[serde(rename = "parity-environment")]
	ParityEnvironment,

	/// Inspect one packaged app directory for the production-parity plan.
	#[serde(rename = "parity-package")]
	ParityPackage,

	/// Read the extension-directory evidence for the production-parity plan.
	#[serde(rename = "parity-extension")]
	ParityExtension,

	/// Compute the production-parity planned run paths.
	#[serde(rename = "parity-plan")]
	ParityPlan,

	/// Assemble and optionally write the `land.production-parity.report/1`
	/// plan report from the artifacts earlier steps recorded.
	#[serde(rename = "parity-report")]
	ParityReport,
}

impl Action {
	/// The wire spelling of this action.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Note => "note",

			Self::AssertEqual => "assert-equal",

			Self::Assert => "assert",

			Self::ConformanceAssert => "conformance-assert",

			Self::Observe => "observe",

			Self::ReplRequest => "repl-request",

			Self::ReplEvaluate => "repl-evaluate",

			Self::CDPEvaluate => "cdp-evaluate",

			Self::WorkbenchCommand => "workbench-command",

			Self::HTTPGet => "http-get",

			Self::LogLocate => "log-locate",

			Self::LogAnalyze => "log-analyze",

			Self::ProcessRun => "process-run",

			Self::ProcessLaunch => "process-launch",

			Self::PackagedLaunch => "packaged-launch",

			Self::ExtensionSuite => "extension-suite",

			Self::FixtureWorkspace => "fixture-workspace",

			Self::ExtensionFixture => "extension-fixture",

			Self::GitFixture => "git-fixture",

			Self::GitObserve => "git-observe",

			Self::GitStage => "git-stage",

			Self::GitUnstage => "git-unstage",

			Self::PackageBinding => "package-binding",

			Self::Diagnostics => "diagnostics",

			Self::ParityEnvironment => "parity-environment",

			Self::ParityPackage => "parity-package",

			Self::ParityExtension => "parity-extension",

			Self::ParityPlan => "parity-plan",

			Self::ParityReport => "parity-report",
		}
	}
}

/// One declared scenario step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
	/// Unique step identifier inside the scenario.
	#[serde(rename = "ID")]
	pub ID: String,

	/// Optional reporting area.
	#[serde(rename = "Area", default)]
	pub Area: Option<String>,

	/// Human-readable title; defaults to `ID`.
	#[serde(rename = "Title", default)]
	pub Title: Option<String>,

	/// The typed action the runner executes.
	#[serde(rename = "Action", default)]
	pub Action: Action,

	/// String arguments consumed by the action.
	#[serde(rename = "Arguments", default)]
	pub Arguments: BBTreeMap<String, String>,

	/// Optional expectation: `pass` (default), `fail` or `skip`.
	#[serde(rename = "Expect", default)]
	pub Expect: Option<String>,
}

impl Step {
	/// Reads one argument by its wire key.
	pub fn Argument(&self, Key: &str) -> Option<&str> {
		self.Arguments.get(Key).map(String::as_str)
	}
}

/// One declarative scenario document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
	/// Scenario schema identifier.
	#[serde(rename = "Schema", default = "Default_Schema")]
	pub Schema: String,

	/// Stable scenario identifier.
	#[serde(rename = "ID")]
	pub ID: String,

	/// Human-readable scenario title; defaults to `ID`.
	#[serde(rename = "Title", default)]
	pub Title: Option<String>,

	/// Adapter family the scenario targets (`plan`, `runtime-probe`,
	/// `selftest`, ...).
	#[serde(rename = "Adapter", default = "Default_Adapter")]
	pub Adapter: String,

	/// Optional scenario description.
	#[serde(rename = "Description", default)]
	pub Description: Option<String>,

	/// Report metadata recorded verbatim in the generated report.
	#[serde(rename = "Metadata", default)]
	pub Metadata: BBTreeMap<String, String>,

	/// Declared steps, in execution order.
	#[serde(rename = "Steps", default)]
	pub Steps: Vec<Step>,
}

impl Definition {
	/// The report title, falling back to the scenario identifier.
	pub fn Report_Title(&self) -> String {
		self.Title
			.clone()
			.filter(|Value| !Value.trim().is_empty())
			.unwrap_or_else(|| self.ID.clone())
	}
}

/// Fills titles from identifiers so reports never carry an empty title.
pub fn Normalize(mut Value: Definition) -> Definition {
	if Value.Title.as_deref().map(str::trim).unwrap_or("").is_empty() {
		Value.Title = Some(Value.ID.clone());
	}

	for Step in &mut Value.Steps {
		if Step.Title.as_deref().map(str::trim).unwrap_or("").is_empty() {
			Step.Title = Some(Step.ID.clone());
		}
	}

	Value
}

/// Default scenario schema identifier.
pub fn Default_Schema() -> String { String::from(SCENARIO_SCHEMA) }

/// Default adapter family.
pub fn Default_Adapter() -> String { String::from("custom") }

/// Validates one Step row: ID is required.
pub fn Validate_Step(Body: &Step) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioStep: ID is required"));
	}

	Ok(())
}

// Canonical ScenarioStep Container kind (`Body = Step`).
Carrier::Define_Container_Kind!(
	StepKind,
	"ScenarioStep",
	Step,
	Columns = ["ID", "Area", "Title", "Action", "Arguments", "Expect"],
	Validate = Validate_Step
);
/// Canonical Container row for one Step.
pub type StepContainer = Carrier::Row<StepKind>;

impl Step {
	/// Wraps this Step row as one canonical Container row.
	pub fn As_Container(&self) -> StepContainer {
		StepContainer::From_Body(
			format!("ScenarioStep:{}", self.ID),
			self.clone(),
		)
	}
}

/// Validates one Definition row: ID is required.
pub fn Validate_Definition(Body: &Definition) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioDefinition: ID is required"));
	}

	Ok(())
}

// Canonical ScenarioDefinition Container kind (`Body = Definition`).
Carrier::Define_Container_Kind!(
	DefinitionKind,
	"ScenarioDefinition",
	Definition,
	Columns = [
		"Schema",
		"ID",
		"Title",
		"Adapter",
		"Description",
		"Metadata",
		"Steps"
	],

	Validate = Validate_Definition
);

/// Canonical Container row for one Definition.
pub type DefinitionContainer = Carrier::Row<DefinitionKind>;

impl Definition {

	/// Wraps this Definition row as one canonical Container row.
	pub fn As_Container(&self) -> DefinitionContainer {
		DefinitionContainer::From_Body(
			format!("ScenarioDefinition:{}", self.ID),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};
