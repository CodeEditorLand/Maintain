//! # Scenario::Log: the extension-host log reader
//!
//! ## Contract
//!
//! - Declares the log reader children: `Header` (first-line `[land-run]`
//!   header), `Locate` (`exthost-run.json` pointer, run directory and legacy
//!   discovery), `Segment` (last run segment parser), `Slice` (appended byte
//!   reader with rotation) and `Analyze` (counts over the latest run and the
//!   whole file).
//! - `Summary`: the flattened facts a scenario step records after reading a
//!   log: selected path, source, run-scoped flag, error counts and failed
//!   activation count.
//! - `MUST` read the same log shapes as the external Node core so reports and
//!   parity fixtures stay comparable.
//!
//! ## Limits
//!
//! - Reads logs only; it never writes, rotates or truncates a log.

pub mod Analyze;

pub mod Header;

pub mod Locate;

pub mod Segment;

pub mod Slice;

/// Flattened facts of one selected extension-host log.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Summary {

	/// Whether a log was found.
	#[serde(rename = "present")]
	pub Present: bool,

	/// Selected log path.
	#[serde(rename = "path")]
	pub Path: Option<String>,

	/// Discovery source of the selected log.
	#[serde(rename = "source")]
	pub Source: Option<String>,

	/// Whether the selected log is run-scoped.
	#[serde(rename = "runScoped")]
	pub Run_Scoped: bool,

	/// Whether a host-start line was found in the segment.
	#[serde(rename = "segmentFound")]
	pub Segment_Found: bool,

	/// Distinct error line count in the segment, including provider failures.
	#[serde(rename = "errorLineCount")]
	pub Error_Line_Count: usize,

	/// Git error line count in the segment.
	#[serde(rename = "gitErrorLineCount")]
	pub Git_Error_Line_Count: usize,

	/// Failed activation count in the segment.
	#[serde(rename = "failedActivationCount")]
	pub Failed_Activation_Count: usize,

	/// Proposal violation count in the segment.
	#[serde(rename = "proposalViolationCount")]
	pub Proposal_Violation_Count: usize,

	/// Duplicate registration count in the segment.
	#[serde(rename = "duplicateRegistrationCount")]
	pub Duplicate_Registration_Count: usize,

	/// Analyzer error line count over the latest run.
	#[serde(rename = "analyzerErrorLineCount")]
	pub Analyzer_Error_Line_Count: usize,

	/// Analyzer relay timeout count over the latest run.
	#[serde(rename = "relayTimeoutCount")]
	pub Relay_Timeout_Count: usize,

	/// Analyzer document retrieval failure count over the latest run.
	#[serde(rename = "documentRetrievalFailureCount")]
	pub Document_Retrieval_Failure_Count: usize,

	/// Provider failure count in the segment.
	#[serde(rename = "providerFailedCount")]
	pub Provider_Failed_Count: usize,

	/// Prettier error line count in the segment.
	#[serde(rename = "prettierErrorLineCount")]
	pub Prettier_Error_Line_Count: usize,

	/// Whether the real Prettier extension appears activated in the segment.
	#[serde(rename = "prettierActivated")]
	pub Prettier_Activated: bool,
}

/// Reads the selected log and flattens its segment and analyzer facts.
pub fn Summarize(Located: &Locate::Located) -> Summary {

	let Some(Selected) = &Located.Selected else {
		return Summary {
			Present: false,

			Path: None,

			Source: None,

			Run_Scoped: false,

			Segment_Found: false,

			Error_Line_Count: 0,

			Git_Error_Line_Count: 0,

			Failed_Activation_Count: 0,

			Proposal_Violation_Count: 0,

			Duplicate_Registration_Count: 0,

			Analyzer_Error_Line_Count: 0,

			Relay_Timeout_Count: 0,

			Document_Retrieval_Failure_Count: 0,

			Provider_Failed_Count: 0,

			Prettier_Error_Line_Count: 0,

			Prettier_Activated: false,
		};
	};

	let Text = std::fs::read_to_string(&Selected.Path).unwrap_or_default();

	let Segment = Segment::Parse(&Text, 40);

	let Run_ID =
		Selected.Run_Metadata.as_ref().map(|Header| Header.Run_ID.as_str());

	let Analyzer =
		Analyze::Analyze(&Selected.Path, &Text, Selected.Run_Scoped, Run_ID);

	Summary {
		Present: true,

		Path: Some(Selected.Path.clone()),

		Source: Some(Selected.Source.clone()),

		Run_Scoped: Selected.Run_Scoped,

		Segment_Found: Segment.Found,

		Error_Line_Count: Segment.Error_Line_Count,

		Git_Error_Line_Count: Segment.Git_Error_Line_Count,

		Failed_Activation_Count: Segment.Failed_Activations.len(),

		Proposal_Violation_Count: Segment.Proposal_Violations.len(),

		Duplicate_Registration_Count: Segment.Duplicate_Registrations.len(),

		Analyzer_Error_Line_Count: Analyzer.Latest_Run.Error_Line_Count,

		Relay_Timeout_Count: Analyzer.Latest_Run.Relay_Timeout_Count,

		Document_Retrieval_Failure_Count: Analyzer
			.Latest_Run
			.Document_Retrieval_Failure_Count,

		Provider_Failed_Count: Segment.Provider_Failures.len(),

		Prettier_Error_Line_Count: Segment.Prettier_Error_Line_Count,

		Prettier_Activated: Segment
			.Activation_Extension_IDs
			.iter()
			.any(|Identifier| Identifier.starts_with("esbenp.prettier-vscode")),
	}
}

// Canonical ScenarioSummary Container kind (`Body = Summary`).
Carrier::Define_Container_Kind!(
	SummaryKind,

	"ScenarioSummary",

	Summary,

	Columns = [
		"Present",

		"Path",

		"Source",

		"Run_Scoped",

		"Segment_Found",

		"Error_Line_Count",

		"Git_Error_Line_Count",

		"Failed_Activation_Count",

		"Proposal_Violation_Count",

		"Duplicate_Registration_Count",

		"Analyzer_Error_Line_Count",

		"Relay_Timeout_Count",

		"Document_Retrieval_Failure_Count",

		"Provider_Failed_Count",

		"Prettier_Error_Line_Count",

		"Prettier_Activated"
	]
);

/// Canonical Container row for one Summary.
pub type SummaryContainer = Carrier::Row<SummaryKind>;

impl Summary {

	/// Wraps this Summary row as one canonical Container row.
	pub fn As_Container(&self) -> SummaryContainer {
		SummaryContainer::From_Body(
			format!("ScenarioSummary:{}", self.Present),

			self.clone(),
		)
	}
}
