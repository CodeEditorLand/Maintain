//! # Performance::Trace: extract benchmark samples from existing trace owners
//!
//! ## Contract
//!
//! - `Collect(Root, Row, Path) -> Result<Vec<u64>, String>`: extracts sample
//!   values for one `Catalog` row from the existing owner named by its source:
//!   - `Hosted::Stage` trace JSONL (`Read_Trace`): total stage wall time or
//!     maximum recorded peak memory;
//!   - `Test::Scenario::Report` report: durations of steps whose ID equals or
//!     extends `Prefix` (passing reports only);
//!   - extension-host log through `Test::Scenario::Log::Segment`: maximum
//!     activation latency from the host start timestamp;
//!   - Mountain development log: `Startup ready in <N>ms` lines;
//!   - size owner (`crate::Ownership::Size::Collect::Report`): bytes summed
//!     over the requested category labels.
//! - `MUST` return `Err` when a source is missing, malformed, has no matching
//!   records or lacks the requested measurement; never invent a zero sample.
//! - `MUST` reuse existing parsers: `Hosted::Stage::Read_Trace`,
//!   `Test::Scenario::Report` serde model and `Test::Scenario::Log::Segment`.
//!
//! ## Limits
//!
//! - Reads trace files only; never runs builds, launches apps or writes
//!   traces.
//! - Stage total wall is the sum of recorded stage wall milliseconds (the same
//!   stage set must be compared); it is not a separate build stopwatch.

/// Extract sample values for one benchmark row.
pub fn Collect(
	Root:&std::path::Path,

	Row:&super::Model::Benchmark,

	Path:Option<&std::path::Path>,
) -> Result<Vec<u64>, String> {
	match Row.Extract {
		super::Model::Extract::Stage_Total_Wall => {
			let At = Require_Path(Row, Path)?;

			let Records = Hosted::Stage::Read_Trace(At)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			if Records.is_empty() {
				return Err(format!("{}: stage trace {} has no records", Row.ID, At.display()));
			}

			Ok(vec![Records.iter().map(|Each| Each.Wall_Millis).sum()])
		},

		super::Model::Extract::Stage_Peak_Memory => {
			let At = Require_Path(Row, Path)?;

			let Records = Hosted::Stage::Read_Trace(At)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			match Records.iter().filter_map(|Each| Each.Peak_Memory_Bytes).max() {
				Some(Value) => Ok(vec![Value]),

				None => Err(format!("{}: stage trace {} has no peak memory measurement", Row.ID, At.display())),
			}
		},

		super::Model::Extract::Scenario_Step { Prefix } => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Read::Fn(At)?;

			let Report:crate::Test::Scenario::Report::Report = serde_json::from_str(&Text)
				.map_err(|Why| format!("{}: scenario report {}: {Why}", Row.ID, At.display()))?;

			if Report.Schema.as_str() != crate::Test::Scenario::Model::REPORT_SCHEMA {
				return Err(format!("{}: scenario report {} has schema `{}`", Row.ID, At.display(), Report.Schema));
			}

			if Report.Verdict != crate::Test::Scenario::Report::Verdict::Pass {
				return Err(format!("{}: scenario report {} verdict is not PASS", Row.ID, At.display()));
			}

			let Prefixed = format!("{Prefix}-");

			let Values:Vec<u64> = Report
				.Results
				.iter()
				.filter(|Each| Each.ID == Prefix || Each.ID.starts_with(Prefixed.as_str()))
				.map(|Each| Each.Duration_Milliseconds)
				.collect();

			if Values.is_empty() {
				return Err(format!("{}: scenario report {} has no `{Prefix}` step", Row.ID, At.display()));
			}

			Ok(Values)
		},

		super::Model::Extract::Extension_Activation => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Read::Fn(At)?;

			let Segment = crate::Test::Scenario::Log::Segment::Parse(&Text, 200);

			let Start = Segment.Start.ok_or_else(|| format!("{}: extension-host log {} has no host start line", Row.ID, At.display()))?;

			if Segment.Activation_Events.is_empty() {
				return Err(format!("{}: extension-host log {} has no activation events", Row.ID, At.display()));
			}

			let Start_Millis = Parse_Timestamp_Millis(&Start.Timestamp)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			let mut Maximum = 0u64;

			for Event in &Segment.Activation_Events {
				let Event_Millis = Parse_Timestamp_Millis(&Event.Timestamp)
					.map_err(|Why| format!("{}: {Why}", Row.ID))?;

				let Delta = Event_Millis.saturating_sub(Start_Millis).max(0) as u64;

				Maximum = Maximum.max(Delta);
			}

			Ok(vec![Maximum])
		},

		super::Model::Extract::Mountain_Startup => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Read::Fn(At)?;

			let Marker = "Startup ready in ";

			let mut Values:Vec<u64> = Vec::new();

			for Line in Text.lines() {
				let Some(Position) = Line.find(Marker) else {
					continue;
				};

				let Rest = Line[Position + Marker.len()..].trim_start();

				let Digits:String = Rest.chars().take_while(|Each| Each.is_ascii_digit()).collect();

				if let Ok(Value) = Digits.parse::<u64>() {
					Values.push(Value);
				}
			}

			if Values.is_empty() {
				return Err(format!("{}: Mountain log {} has no `{Marker}<N>ms` line", Row.ID, At.display()));
			}

			Ok(Values)
		},

		super::Model::Extract::Size_Categories { Categories } => {
			let Report = crate::Ownership::Size::Collect::Report(Root)
				.map_err(|Why| format!("{}: size report: {Why}", Row.ID))?;

			let Total:u64 = Report
				.Entries
				.iter()
				.filter(|Each| Categories.iter().any(|Category| Each.Category.Label() == *Category))
				.map(|Each| Each.Bytes)
				.sum();

			Ok(vec![Total])
		},
	}
}

fn Require_Path<'A>(
	Row:&super::Model::Benchmark,

	Path:Option<&'A std::path::Path>,
) -> Result<&'A std::path::Path, String> {
	Path.ok_or_else(|| format!("{}: a trace path is required for source `{}`", Row.ID, Row.Source.As_Str()))
}

/// Parse a `YYYY-MM-DD HH:MM:SS[.fff]` log timestamp to Unix milliseconds.
fn Parse_Timestamp_Millis(Text:&str) -> Result<i64, String> {
	let Trimmed = Text.trim();

	for Format in ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%d %H:%M:%S"] {
		if let Ok(Parsed) = chrono::NaiveDateTime::parse_from_str(Trimmed, Format) {
			return Ok(Parsed.and_utc().timestamp_millis());
		}
	}

	Err(format!("unparseable log timestamp `{Trimmed}`"))
}
