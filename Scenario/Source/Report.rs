//! # Scenario::Report: the scenario report model and its writers
//!
//! ## Contract
//!
//! - `Report`: the `land.scenario-runner.report/1` document with the exact
//!   external wire keys (`schema`, `runner`, `generatedAt`, `startedAt`,
//!   `finishedAt`, `elapsedMilliseconds`, `verdict`, `scenario`, `metadata`,
//!   `results`, `summary`).
//! - `Create(&Definition, Metadata) -> Report`: a fresh report whose verdict
//!   starts at `FAIL` until `Finalize` computes it from the results.
//! - `Record(&mut Report, Step_Result)`: appends one step result and recomputes
//!   the summary.
//! - `Finalize(&mut Report, Elapsed_Milliseconds)`: stamps the finish time,
//!   recomputes the summary and sets `PASS` only when no step failed or
//!   errored.
//! - `Write(&Report, At) -> Result<PathBuf, String>`: pretty JSON with a
//!   trailing newline through `Hosted::File::WriteAtomic`.
//! - `Write_Text(Text, At) -> Result<PathBuf, String>`: text report writer.
//! - `Markdown(&Report) -> String`: delegates to `Report::Markdown::Render`.
//! - `Timestamp() -> String`: UTC RFC 3339 milliseconds with a `Z` suffix,
//!   equal to the JavaScript `toISOString()` spelling.
//! - `MUST` keep `Summary` counts consistent with `Status`; `Summarize` is the
//!   single counting function.
//!
//! ## Limits
//!
//! - `metadata` values are strings; structured metadata stays in the scenario's
//!   own artifact (for example the production-parity report).

pub mod Markdown;

/// Step counts for one report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {

	/// Total step results.
	#[serde(rename = "total")]
	pub Total: usize,

	/// Steps with `PASS`.
	#[serde(rename = "passed")]
	pub Passed: usize,

	/// Steps with `FAIL`.
	#[serde(rename = "failed")]
	pub Failed: usize,

	/// Steps with `WARN`.
	#[serde(rename = "warned")]
	pub Warned: usize,

	/// Steps with `SKIP`.
	#[serde(rename = "skipped")]
	pub Skipped: usize,

	/// Steps with `ERROR` or an unknown status.
	#[serde(rename = "errored")]
	pub Errored: usize,
}

impl Summary {

	/// Counts every result status once.
	pub fn Summarize(Results: &[Step_Result]) -> Self {
		let mut Counts = Self::default();

		for Result in Results {
			Counts.Total += 1;

			match Result.Status {
				Status::Pass => Counts.Passed += 1,

				Status::Fail => Counts.Failed += 1,

				Status::Warn => Counts.Warned += 1,

				Status::Skip => Counts.Skipped += 1,

				Status::Error => Counts.Errored += 1,
			}
		}

		Counts
	}

	/// The report verdict: `PASS` only when nothing failed or errored.
	pub fn Verdict(&self) -> Verdict {
		if self.Failed == 0 && self.Errored == 0 {
			Verdict::Pass
		} else {
			Verdict::Fail
		}
	}
}

/// Report verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {

	/// No step failed or errored.
	#[serde(rename = "PASS")]
	Pass,

	/// At least one step failed or errored.
	#[serde(rename = "FAIL")]
	Fail,
}

impl Verdict {

	/// The report spelling of this verdict.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Pass => "PASS",

			Self::Fail => "FAIL",
		}
	}
}

/// One recorded step result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step_Result {

	/// Step identifier.
	#[serde(rename = "id")]
	pub ID: String,

	/// Optional reporting area.
	#[serde(rename = "area")]
	pub Area: Option<String>,

	/// Step title.
	#[serde(rename = "title")]
	pub Title: String,

	/// Step status.
	#[serde(rename = "status")]
	pub Status: Status,

	/// Duration in milliseconds.
	#[serde(rename = "durationMilliseconds")]
	pub Duration_Milliseconds: u64,

	/// Optional detail text.
	#[serde(rename = "detail")]
	pub Detail: Option<String>,

	/// Optional error text; omitted when absent.
	#[serde(
		rename = "error",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Error: Option<String>,
}

/// The scenario reference recorded in a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scenario_Reference {
	/// Scenario schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// Scenario identifier.
	#[serde(rename = "id")]
	pub ID: String,

	/// Scenario title.
	#[serde(rename = "title")]
	pub Title: String,

	/// Adapter family.
	#[serde(rename = "adapter")]
	pub Adapter: String,
}

/// One `land.scenario-runner.report/1` document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
	/// Report schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// Runner version.
	#[serde(rename = "runner")]
	pub Runner: String,

	/// Report generation timestamp.
	#[serde(rename = "generatedAt")]
	pub Generated_At: String,

	/// Scenario start timestamp.
	#[serde(rename = "startedAt")]
	pub Started_At: Option<String>,

	/// Scenario finish timestamp.
	#[serde(rename = "finishedAt")]
	pub Finished_At: Option<String>,

	/// Total elapsed milliseconds.
	#[serde(rename = "elapsedMilliseconds")]
	pub Elapsed_Milliseconds: u64,

	/// Report verdict.
	#[serde(rename = "verdict")]
	pub Verdict: Verdict,

	/// Scenario reference.
	#[serde(rename = "scenario")]
	pub Scenario: Option<Scenario_Reference>,

	/// Report metadata.
	#[serde(rename = "metadata")]
	pub Metadata: BBTreeMap<String, String>,

	/// Recorded step results.
	#[serde(rename = "results")]
	pub Results: Vec<Step_Result>,

	/// Step summary.
	#[serde(rename = "summary")]
	pub Summary: Summary,
}

/// Current UTC time in JavaScript `toISOString()` spelling.
pub fn Timestamp() -> String {
	chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// Creates a fresh report for one scenario definition.
pub fn Create(
	Definition: &Definition,

	Metadata: BBTreeMap<String, String>,
) -> Report {
	Report {
		Schema: String::from(REPORT_SCHEMA),

		Runner: String::from(RUNNER_VERSION),

		Generated_At: Timestamp(),

		Started_At: None,

		Finished_At: None,

		Elapsed_Milliseconds: 0,

		Verdict: Verdict::Fail,

		Scenario: Some(Scenario_Reference {
			Schema: Definition.Schema.clone(),

			ID: Definition.ID.clone(),

			Title: Definition.Report_Title(),

			Adapter: Definition.Adapter.clone(),
		}),

		Metadata,

		Results: Vec::new(),

		Summary: Summary::default(),
	}
}

/// Appends one step result and recomputes the summary.
pub fn Record(Report: &mut Report, Entry: Step_Result) {
	Report.Results.push(Entry);

	Report.Summary = Summary::Summarize(&Report.Results);
}

/// Stamps the finish time, recomputes the summary and sets the verdict.
pub fn Finalize(Report: &mut Report, Elapsed_Milliseconds: u64) {
	Report.Finished_At = Some(Timestamp());

	Report.Elapsed_Milliseconds = Elapsed_Milliseconds;

	Report.Summary = Summary::Summarize(&Report.Results);

	Report.Verdict = Report.Summary.Verdict();
}

/// Writes one pretty JSON report and returns its destination path.
pub fn Write(Report: &Report, At: &Path) -> Result<PathBuf, String> {
	let mut Text = serde_json::to_string_pretty(Report)
		.map_err(|Cause| format!("scenario report JSON: {Cause}"))?;

	Text.push('\n');

	Hosted::File::WriteAtomic::Fn(At, &Text)?;

	Ok(At.to_path_buf())
}

/// Writes one text report, terminating it with a newline.
pub fn Write_Text(Text: &str, At: &Path) -> Result<PathBuf, String> {
	let mut Content = Text.to_string();

	if !Content.ends_with('\n') {
		Content.push('\n');
	}

	Hosted::File::WriteAtomic::Fn(At, &Content)?;

	Ok(At.to_path_buf())
}

/// Renders one report as the generic scenario Markdown table.
pub fn Markdown(Report: &Report) -> String {
	let Document = Markdown::Document {
		Title: Report
			.Scenario
			.as_ref()
			.map(|Value| Value.Title.clone())
			.unwrap_or_else(|| String::from("unnamed")),

		ID: Report
			.Scenario
			.as_ref()
			.map(|Value| Value.ID.clone())
			.unwrap_or_else(|| String::from("none")),

		Adapter: Report
			.Scenario
			.as_ref()
			.map(|Value| Value.Adapter.clone())
			.unwrap_or_else(|| String::from("custom")),

		Generated_At: Report.Generated_At.clone(),

		Verdict: String::from(Report.Verdict.Label()),

		Passed: Report.Summary.Passed,

		Total: Report.Summary.Total,

		Failed: Report.Summary.Failed,

		Errored: Report.Summary.Errored,

		Skipped: Report.Summary.Skipped,

		Results: Report
			.Results
			.iter()
			.map(|Result| {
				Markdown::Entry {
					Title: Result.Title.clone(),

					Status: String::from(Result.Status.Label()),

					Duration_Milliseconds: Result.Duration_Milliseconds,

					Detail: Result.Detail.clone(),

					Error: Result.Error.clone(),
				}
			})
			.collect(),
	};

	Markdown::Render(&Document)
}

// Canonical ScenarioSummary Container kind (`Body = Summary`).
Carrier::Define_Container_Kind!(
	SummaryKind,
	"ScenarioSummary",
	Summary,
	Columns = ["Total", "Passed", "Failed", "Warned", "Skipped", "Errored"]
);
/// Canonical Container row for one Summary.
pub type SummaryContainer = Carrier::Row<SummaryKind>;

impl Summary {
	/// Wraps this Summary row as one canonical Container row.
	pub fn As_Container(&self) -> SummaryContainer {
		SummaryContainer::From_Body(
			format!("ScenarioSummary:{}", self.Total),
			self.clone(),
		)
	}
}

/// Validates one Step_Result row: ID is required.
pub fn Validate_Step_Result(Body: &Step_Result) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioStep_Result: ID is required"));
	}

	Ok(())
}

// Canonical ScenarioStep_Result Container kind (`Body = Step_Result`).
Carrier::Define_Container_Kind!(
	Step_ResultKind,
	"ScenarioStep_Result",
	Step_Result,
	Columns = [
		"ID",
		"Area",
		"Title",
		"Status",
		"Duration_Milliseconds",
		"Detail",
		"Error"
	],

	Validate = Validate_Step_Result
);

/// Canonical Container row for one Step_Result.
pub type Step_ResultContainer = Carrier::Row<Step_ResultKind>;

impl Step_Result {

	/// Wraps this Step_Result row as one canonical Container row.
	pub fn As_Container(&self) -> Step_ResultContainer {
		Step_ResultContainer::From_Body(
			format!("ScenarioStep_Result:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one Scenario_Reference row: ID is required.
pub fn Validate_Scenario_Reference(
	Body: &Scenario_Reference,
) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioScenario_Reference: ID is required"));
	}

	Ok(())
}

// Canonical ScenarioScenario_Reference Container kind (`Body = Scenario_Reference`).
Carrier::Define_Container_Kind!(
	Scenario_ReferenceKind,

	"ScenarioScenario_Reference",

	Scenario_Reference,

	Columns = ["Schema", "ID", "Title", "Adapter"],

	Validate = Validate_Scenario_Reference
);

/// Canonical Container row for one Scenario_Reference.
pub type Scenario_ReferenceContainer = Carrier::Row<Scenario_ReferenceKind>;

impl Scenario_Reference {

	/// Wraps this Scenario_Reference row as one canonical Container row.
	pub fn As_Container(&self) -> Scenario_ReferenceContainer {
		Scenario_ReferenceContainer::From_Body(
			format!("ScenarioScenario_Reference:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one Report row: Schema is required.
pub fn Validate_Report(Body: &Report) -> Result<(), String> {

	if Body.Schema.trim().is_empty() {
		return Err(String::from("ScenarioReport: Schema is required"));
	}

	Ok(())
}

// Canonical ScenarioReport Container kind (`Body = Report`).
Carrier::Define_Container_Kind!(
	ReportKind,

	"ScenarioReport",

	Report,

	Columns = [
		"Schema",

		"Runner",

		"Generated_At",

		"Started_At",

		"Finished_At",

		"Elapsed_Milliseconds",

		"Verdict",

		"Scenario",

		"Metadata",

		"Results",

		"Summary"
	],

	Validate = Validate_Report
);

/// Canonical Container row for one Report.
pub type ReportContainer = Carrier::Row<ReportKind>;

impl Report {

	/// Wraps this Report row as one canonical Container row.
	pub fn As_Container(&self) -> ReportContainer {
		ReportContainer::From_Body(
			format!("ScenarioReport:{}", self.Schema),

			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use super::Model::{Definition, REPORT_SCHEMA, RUNNER_VERSION, Status};
