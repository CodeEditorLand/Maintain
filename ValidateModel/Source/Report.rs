//! # ValidateModel::Report: the shared report and severity model for static validators
//!
//! ## Contract
//!
//! - `Level`: the four severities every validator emits: `Error` fails the run,
//!   `Warning` fails only under `--Strict`, `Info` never fails and `Pass` is
//!   printed only when not quiet.
//! - `Report`: one named validator result carrying ordered `Result` rows.
//! - `Report::Check`: pushes `Pass` when the condition holds and `Error` with
//!   the same detail otherwise.
//! - `Report::Counts`: counts rows per severity; `Report::Ok(Strict)` is true
//!   exactly when there are no errors and, under strict mode, no warnings.
//! - `Report::Print(JSON, Quiet, Strict)`: prints either the `--JSON` object `{
//!   name, ok, strict, counts, results }` or the line-oriented report
//!   (`PASS`/`INFO`/`WARN`/`FAIL` rows and a summary line), and returns whether
//!   the run passed.
//! - `Report::To_JSON_With(Strict, Extra)` and `Report::Print_With(JSON, Quiet,
//!   Strict, Extra)`: the same projections with one optional extra top-level
//!   key (the `selection` plan of a change-impact run); the plain
//!   `To_JSON`/`Print` forms stay unchanged for full runs.
//! - `MUST` preserve row order and every detail verbatim so the Rust CLI
//!   reports the same findings as the JavaScript validators it replaces
//!   (mechanism: one `Results` vector, no filtering in `Print`).
//! - `MUST NOT` decide policy beyond severity; validators own their checks.
//!
//! ## Limits
//!
//! - Counts are per report, not deduplicated across reports; the aggregated run
//!   prefixes each row with `[<validator>]`.
//! - Text output is UTF-8 on stdout; JSON is pretty-printed with two spaces
//!   like the JavaScript harness.

/// Severity of one validator result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {

	/// Fails the run.
	Error,

	/// Fails only under `--Strict`.
	Warning,

	/// Never fails; a skip or an inventory note.
	Info,

	/// Printed when not quiet.
	Pass,
}

impl Level {

	/// The lower-case spelling used in JSON output.
	pub fn As_Str(self) -> &'static str {
		match self {
			Level::Error => "error",

			Level::Warning => "warning",

			Level::Info => "info",

			Level::Pass => "pass",
		}
	}
}

/// One validator result row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Result {

	/// Short check name.
	pub Check: String,

	/// Detail text, empty when there is none.
	pub Detail: String,

	/// Severity.
	pub Level: Level,
}

/// Per-severity counts for one report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {

	/// Number of `Error` rows.
	pub Error: usize,

	/// Number of `Warning` rows.
	pub Warning: usize,

	/// Number of `Info` rows.
	pub Info: usize,

	/// Number of `Pass` rows.
	pub Pass: usize,
}

/// One named validator report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {

	/// Short validator name used in the summary line.
	pub Name: String,

	/// Ordered result rows.
	pub Results: Vec<Result>,
}

/// Validates one validator result row: Check is required.
pub fn Validate_Result(Body: &Result) -> std::result::Result<(), String> {

	if Body.Check.trim().is_empty() {
		return Err(String::from("validate result: Check is required"));
	}

	Ok(())
}

/// Validates one named validator report: Name is required and every result row
/// carries a Check.
pub fn Validate_Report(Body: &Report) -> std::result::Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("validate report: Name is required"));
	}

	for Each in &Body.Results {
		Validate_Result(Each)?;
	}

	Ok(())
}

// Canonical validator-result Container kind (`Body = Result`).
Carrier::Define_Container_Kind!(
	ResultKind,

	"ValidateResult",

	Result,

	Columns = ["Check", "Detail", "Level"],

	Validate = Validate_Result
);

/// Canonical Container row for one validator result row.
pub type ResultContainer = Carrier::Row<ResultKind>;

// Canonical per-severity counts Container kind (`Body = Counts`).
Carrier::Define_Container_Kind!(
	CountsKind,

	"ValidateCounts",

	Counts,

	Columns = ["Error", "Warning", "Info", "Pass"]
);

/// Canonical Container row for per-severity counts.
pub type CountsContainer = Carrier::Row<CountsKind>;

// Canonical validator-report Container kind (`Body = Report`).
Carrier::Define_Container_Kind!(
	ReportKind,

	"ValidateReport",

	Report,

	Columns = ["Name", "Results"],

	Validate = Validate_Report
);

/// Canonical Container row for one named validator report.
pub type ReportContainer = Carrier::Row<ReportKind>;

impl Result {

	/// Wraps this result row as one canonical Container row.
	pub fn As_Container(&self) -> ResultContainer {
		ResultContainer::From_Body(
			format!("ValidateResult:{}", self.Check),

			self.clone(),
		)
	}
}

impl Counts {

	/// Total rows across all severities, measured in Containers (1 row = 1 C).
	pub fn Total(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(
			(self.Error + self.Warning + self.Info + self.Pass) as u64,
		)
	}

	/// Error rows measured in Containers.
	pub fn Error_Count(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Error as u64)
	}

	/// Warning rows measured in Containers.
	pub fn Warning_Count(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Warning as u64)
	}

	/// Wraps these counts as one canonical Container row.
	pub fn As_Container(&self) -> CountsContainer {
		CountsContainer::From_Body(String::from("ValidateCounts"), *self)
	}
}

impl Report {

	/// Wraps this report as one canonical Container row.
	pub fn As_Container(&self) -> ReportContainer {
		ReportContainer::From_Body(
			format!("ValidateReport:{}", self.Name),

			self.clone(),
		)
	}
}

impl Report {

	/// Create an empty report for one validator name.
	pub fn New(Name: &str) -> Self {
		Self { Name: Name.to_string(), Results: Vec::new() }
	}

	fn Push(&mut self, Level: Level, Check: &str, Detail: &str) {
		self.Results.push(Result {
			Check: Check.to_string(),
			Detail: Detail.to_string(),
			Level,
		});
	}

	/// Push a `Pass` when `Condition` holds, otherwise an `Error`.
	pub fn Check(&mut self, Check: &str, Condition: bool, Detail: &str) {
		match Condition {
			true => self.Push(Level::Pass, Check, Detail),

			false => self.Push(Level::Error, Check, Detail),
		}
	}

	/// Push an `Error` row.
	pub fn Error(&mut self, Check: &str, Detail: &str) {
		self.Push(Level::Error, Check, Detail);
	}

	/// Push a `Warning` row.
	pub fn Warn(&mut self, Check: &str, Detail: &str) {
		self.Push(Level::Warning, Check, Detail);
	}

	/// Push an `Info` row.
	pub fn Info(&mut self, Check: &str, Detail: &str) {
		self.Push(Level::Info, Check, Detail);
	}

	/// Push a `Pass` row.
	pub fn Pass(&mut self, Check: &str, Detail: &str) {
		self.Push(Level::Pass, Check, Detail);
	}

	/// Append every row of `Other` to this report, preserving order.
	pub fn Extend(&mut self, Other: &Report) {
		self.Results.extend(Other.Results.iter().cloned());
	}

	/// Count rows by severity.
	pub fn Counts(&self) -> Counts {
		let mut Out = Counts::default();

		for Each in &self.Results {
			match Each.Level {
				Level::Error => Out.Error += 1,

				Level::Warning => Out.Warning += 1,

				Level::Info => Out.Info += 1,

				Level::Pass => Out.Pass += 1,
			}
		}

		Out
	}

	/// Whether the report passes: no errors, and no warnings under `Strict`.
	pub fn Ok(&self, Strict: bool) -> bool {
		let Counts = self.Counts();

		Counts.Error == 0 && (!Strict || Counts.Warning == 0)
	}

	/// The `--JSON` object: `{ name, ok, strict, counts, results }`.
	pub fn To_JSON(&self, Strict: bool) -> serde_json::Value {
		let Counts = self.Counts();

		let Rows: Vec<serde_json::Value> = self
			.Results
			.iter()
			.map(|Each| {
				serde_json::json!({
					"Check": Each.Check,
					"Detail": Each.Detail,
					"Level": Each.Level.As_Str(),
				})
			})
			.collect();

		serde_json::json!({
			"counts": {
				"error": Counts.Error,
				"info": Counts.Info,
				"pass": Counts.Pass,
				"warning": Counts.Warning,
			},
			"name": self.Name,
			"ok": self.Ok(Strict),
			"results": Rows,
			"strict": Strict,
		})
	}

	/// The `--JSON` object with one optional extra top-level key; an existing
	/// key with the same name is replaced.
	pub fn To_JSON_With(
		&self,

		Strict: bool,

		Extra: Option<(&str, serde_json::Value)>,
	) -> serde_json::Value {
		let mut Value = self.To_JSON(Strict);

		if let (Some((Key, Extra)), Some(Object)) =
			(Extra, Value.as_object_mut())

		{
			Object.insert(Key.to_string(), Extra);
		}

		Value
	}

	/// The `--JSON` object with several optional extra top-level keys; each
	/// key replaces an existing key of the same name.
	pub fn To_JSON_With_Extras(
		&self,

		Strict: bool,

		Extras: &[(&str, serde_json::Value)],
	) -> serde_json::Value {
		let mut Value = self.To_JSON(Strict);

		if let Some(Object) = Value.as_object_mut() {
			for (Key, Extra) in Extras {
				Object.insert((*Key).to_string(), Extra.clone());
			}
		}

		Value
	}

	/// Canonical JSON lines of this report owner: one line per result row and
	/// one final summary line (`kind: "summary"`).
	pub fn To_JSONL(&self, Strict: bool) -> String {
		let mut Out = String::new();

		for Each in &self.Results {
			let Value = serde_json::json!({
				"check": Each.Check,
				"detail": Each.Detail,
				"kind": "result",
				"level": Each.Level.As_Str(),
			});

			if let Ok(Line) = serde_json::to_string(&Value) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		let Counts = self.Counts();

		let Summary = serde_json::json!({
			"counts": {
				"error": Counts.Error,
				"info": Counts.Info,
				"pass": Counts.Pass,
				"warning": Counts.Warning,
			},
			"kind": "summary",
			"name": self.Name,
			"ok": self.Ok(Strict),
			"strict": Strict,
		});

		if let Ok(Line) = serde_json::to_string(&Summary) {
			Out.push_str(&Line);

			Out.push('\n');
		}

		Out
	}

	/// Print the report with several optional extra top-level JSON keys; the
	/// plain text form is delegated to `Print` unchanged.
	pub fn Print_With_Extras(
		&self,

		JSON: bool,

		Quiet: bool,

		Strict: bool,

		Extras: &[(&str, serde_json::Value)],
	) -> bool {
		if !JSON {
			return self.Print(false, Quiet, Strict);
		}

		let Passed = self.Ok(Strict);

		let Text = serde_json::to_string_pretty(
			&self.To_JSON_With_Extras(Strict, Extras),
		)
		.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");

		Passed
	}

	/// Print the report with one optional extra top-level JSON key; the plain
	/// text form is delegated to `Print` unchanged.
	pub fn Print_With(
		&self,

		JSON: bool,

		Quiet: bool,

		Strict: bool,

		Extra: Option<(&str, serde_json::Value)>,
	) -> bool {
		if !JSON {
			return self.Print(false, Quiet, Strict);
		}

		let Passed = self.Ok(Strict);

		let Text =
			serde_json::to_string_pretty(&self.To_JSON_With(Strict, Extra))
				.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");

		Passed
	}

	/// Print the report and return whether it passed.
	pub fn Print(&self, JSON: bool, Quiet: bool, Strict: bool) -> bool {
		let Counts = self.Counts();

		let Passed = self.Ok(Strict);

		if JSON {
			let Text = serde_json::to_string_pretty(&self.To_JSON(Strict))
				.unwrap_or_else(|_| String::from("{}"));

			println!("{Text}");

			return Passed;
		}

		for Each in &self.Results {
			let Suffix = match Each.Detail.is_empty() {
				true => String::new(),

				false => format!(" :: {}", Each.Detail),
			};

			match Each.Level {
				Level::Pass => {
					if !Quiet {
						println!("PASS  {}{}", Each.Check, Suffix);
					}
				},

				Level::Info => {
					if !Quiet {
						println!("INFO  {}{}", Each.Check, Suffix);
					}
				},

				Level::Warning => {
					println!("WARN  {}{}", Each.Check, Suffix);
				},

				Level::Error => {
					println!("FAIL  {}{}", Each.Check, Suffix);
				},
			}
		}

		let Warnings = match Counts.Warning > 0 {
			true => format!(", {} warning(s)", Counts.Warning),

			false => String::new(),
		};

		let Strict_Mark = match Strict {
			true => " [strict]",

			false => "",
		};

		println!(
			"\n{}: {} passed, {} failed{}{}",

			self.Name, Counts.Pass, Counts.Error, Warnings, Strict_Mark
		);

		Passed
	}
}
