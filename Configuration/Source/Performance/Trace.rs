//! # Performance::Trace: extract benchmark samples from existing trace owners
//!
//! ## Contract
//!
//! - `Collect(Root, Row, Path) -> Result<Vec<u64>, String>`: extracts sample
//!   values for one `Catalog` row from the existing owner named by its source:
//!   - `Hosted::Stage` trace JSONL (`Read_Trace`): total stage wall time or
//!     maximum recorded peak memory;
//!   - `Scenario::Report` report: durations of steps whose ID equals or extends
//!     `Prefix` (passing reports only);
//!   - extension-host log through `Scenario::Log::Segment`: maximum activation
//!     latency from the host start timestamp, or the maximum latency of
//!     activations whose activation event equals one named event (the `*`
//!     startup burst);
//!   - Mountain development log: `Startup ready in <N>ms` lines;
//!   - size owner (`crate::Ownership::Size::Collect::Report`): bytes summed
//!     over the requested category labels;
//!   - OTLP trace payloads (the JSON bodies the existing Mountain/Cocoon
//!     `otel_span!`/`otel_event!` hooks post to `/v1/traces`): duration of
//!     every span named `Name`, or the milliseconds between a `From` and a `To`
//!     timestamp (a wire name or a `mountain:lifecycle:phase` event selected by
//!     its generated `lifecycle.phase` attribute).
//! - `MUST` return `Err` when a source is missing, malformed, has no matching
//!   records or lacks the requested measurement; never invent a zero sample.
//! - `MUST` reuse existing parsers: `Hosted::Stage::Read_Trace`,
//!   `Scenario::Report` serde model and `Scenario::Log::Segment`. OTLP payloads
//!   are read through `serde_json` only (one or more concatenated
//!   `resourceSpans` documents per file) and the lifecycle phase event name and
//!   attribute key come from the generated
//!   `Common::Generated::TelemetrySchema`.
//!
//! ## Limits
//!
//! - Reads trace files only; never runs builds, launches apps or writes traces.
//! - Stage total wall is the sum of recorded stage wall milliseconds (the same
//!   stage set must be compared); it is not a separate build stopwatch.

/// Extract sample values for one benchmark row.
pub fn Collect(
	Root: &std::path::Path,

	Row: &::PerformanceCore::Model::Benchmark,

	Path: Option<&std::path::Path>,
) -> Result<Vec<u64>, String> {
	match Row.Extract {
		::PerformanceCore::Model::Extract::Stage_Total_Wall => {
			let At = Require_Path(Row, Path)?;

			let Records = Hosted::Stage::Read_Trace(At)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			if Records.is_empty() {
				return Err(format!(
					"{}: stage trace {} has no records",
					Row.ID,
					At.display()
				));
			}

			Ok(vec![Records.iter().map(|Each| Each.Wall_Millis).sum()])
		},

		::PerformanceCore::Model::Extract::Stage_Peak_Memory => {
			let At = Require_Path(Row, Path)?;

			let Records = Hosted::Stage::Read_Trace(At)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			match Records.iter().filter_map(|Each| Each.Peak_Memory_Bytes).max()
			{
				Some(Value) => Ok(vec![Value]),

				None => {
					Err(format!(
						"{}: stage trace {} has no peak memory measurement",
						Row.ID,
						At.display()
					))
				},
			}
		},

		::PerformanceCore::Model::Extract::Scenario_Step { Prefix } => {
			let At = Require_Path(Row, Path)?;

			let Handle = std::fs::File::open(At)
				.map_err(|Why| format!("read {}: {Why}", At.display()))?;

			let Report: Scenario::Report::Report =
				serde_json::from_reader(std::io::BufReader::new(Handle))
					.map_err(|Why| {
						format!(
							"{}: scenario report {}: {Why}",
							Row.ID,
							At.display()
						)
					})?;

			if Report.Schema.as_str() != ::Scenario::Model::REPORT_SCHEMA {
				return Err(format!(
					"{}: scenario report {} has schema `{}`",
					Row.ID,
					At.display(),
					Report.Schema
				));
			}

			if Report.Verdict != ::Scenario::Report::Verdict::Pass {
				return Err(format!(
					"{}: scenario report {} verdict is not PASS",
					Row.ID,
					At.display()
				));
			}

			let Prefixed = format!("{Prefix}-");

			let Values: Vec<u64> = Report
				.Results
				.iter()
				.filter(|Each| {
					Each.ID == Prefix || Each.ID.starts_with(Prefixed.as_str())
				})
				.map(|Each| Each.Duration_Milliseconds)
				.collect();

			if Values.is_empty() {
				return Err(format!(
					"{}: scenario report {} has no `{Prefix}` step",
					Row.ID,
					At.display()
				));
			}

			Ok(Values)
		},

		::PerformanceCore::Model::Extract::Extension_Activation => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Reads::Read::Fn(At)?;

			let Segment = ::Scenario::Log::Segment::Parse(&Text, 200);

			let Start = Segment.Start.ok_or_else(|| {
				format!(
					"{}: extension-host log {} has no host start line",
					Row.ID,
					At.display()
				)
			})?;

			if Segment.Activation_Events.is_empty() {
				return Err(format!(
					"{}: extension-host log {} has no activation events",
					Row.ID,
					At.display()
				));
			}

			let Start_Millis = Parse_Timestamp_Millis(&Start.Timestamp)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			let mut Maximum = 0u64;

			for Event in &Segment.Activation_Events {
				let Event_Millis = Parse_Timestamp_Millis(&Event.Timestamp)
					.map_err(|Why| format!("{}: {Why}", Row.ID))?;

				let Delta =
					Event_Millis.saturating_sub(Start_Millis).max(0) as u64;

				Maximum = Maximum.max(Delta);
			}

			Ok(vec![Maximum])
		},

		::PerformanceCore::Model::Extract::Extension_Activation_Event {
			Event,
		} => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Reads::Read::Fn(At)?;

			let Segment = ::Scenario::Log::Segment::Parse(&Text, 200);

			let Start = Segment.Start.ok_or_else(|| {
				format!(
					"{}: extension-host log {} has no host start line",
					Row.ID,
					At.display()
				)
			})?;

			let Start_Millis = Parse_Timestamp_Millis(&Start.Timestamp)
				.map_err(|Why| format!("{}: {Why}", Row.ID))?;

			let mut Maximum: Option<u64> = None;

			for Activation in &Segment.Activation_Events {
				if Activation.Activation_Event != Event {
					continue;
				}

				let Event_Millis =
					Parse_Timestamp_Millis(&Activation.Timestamp)
						.map_err(|Why| format!("{}: {Why}", Row.ID))?;

				let Delta =
					Event_Millis.saturating_sub(Start_Millis).max(0) as u64;

				Maximum =
					Some(Maximum.map_or(Delta, |Current| Current.max(Delta)));
			}

			match Maximum {
				Some(Value) => Ok(vec![Value]),

				None => {
					Err(format!(
						"{}: extension-host log {} has no activation event `{Event}`",
						Row.ID,
						At.display()
					))
				},
			}
		},

		::PerformanceCore::Model::Extract::OTLP_Span { Event } => {
			let At = Require_Path(Row, Path)?;

			let Spans = Parse_OTLP_Spans(At)?;

			let Name = Event.ID();

			let Values: Vec<u64> = Spans
				.iter()
				.filter(|Span| Span.Name == Name)
				.map(OTLP_Span::Duration_Milliseconds)
				.collect();

			if Values.is_empty() {
				return Err(format!(
					"{}: OTLP trace {} has no span named `{Name}`",
					Row.ID,
					At.display()
				));
			}

			Ok(Values)
		},

		::PerformanceCore::Model::Extract::OTLP_Offset { From, To } => {
			let At = Require_Path(Row, Path)?;

			let Spans = Parse_OTLP_Spans(At)?;

			let From_Starts = Select_Starts(&Spans, From);

			let To_Starts = Select_Starts(&Spans, To);

			if From_Starts.is_empty() {
				return Err(format!(
					"{}: OTLP trace {} has no `{}` timestamp",
					Row.ID,
					At.display(),
					From.Label()
				));
			}

			if To_Starts.is_empty() {
				return Err(format!(
					"{}: OTLP trace {} has no `{}` timestamp",
					Row.ID,
					At.display(),
					To.Label()
				));
			}

			let mut Values: Vec<u64> = Vec::new();

			for (Index, From_Start) in From_Starts.iter().enumerate() {
				let Next_From =
					From_Starts.get(Index + 1).copied().unwrap_or(u64::MAX);

				let Some(To_Start) = To_Starts
					.iter()
					.copied()
					.find(|Start| *Start >= *From_Start && *Start < Next_From)
				else {
					continue;
				};

				Values.push(To_Start.saturating_sub(*From_Start) / 1_000_000);
			}

			if Values.is_empty() {
				return Err(format!(
					"{}: OTLP trace {} has no `{}` at or after any `{}`",
					Row.ID,
					At.display(),
					To.Label(),
					From.Label()
				));
			}

			Ok(Values)
		},

		::PerformanceCore::Model::Extract::Mountain_Startup => {
			let At = Require_Path(Row, Path)?;

			let Text = Hosted::File::Reads::Read::Fn(At)?;

			let Marker = "Startup ready in ";

			let mut Values: Vec<u64> = Vec::new();

			for Line in Text.lines() {
				let Some(Position) = Line.find(Marker) else {
					continue;
				};

				let Rest = Line[Position + Marker.len()..].trim_start();

				let Digits: String = Rest
					.chars()
					.take_while(|Each| Each.is_ascii_digit())
					.collect();

				if let Ok(Value) = Digits.parse::<u64>() {
					Values.push(Value);
				}
			}

			if Values.is_empty() {
				return Err(format!(
					"{}: Mountain log {} has no `{Marker}<N>ms` line",
					Row.ID,
					At.display()
				));
			}

			Ok(Values)
		},

		::PerformanceCore::Model::Extract::Size_Categories { Categories } => {
			let Report = crate::Ownership::Size::Collect::Report(Root)
				.map_err(|Why| format!("{}: size report: {Why}", Row.ID))?;

			let Total: u64 = Report
				.Entries
				.iter()
				.filter(|Each| {
					Categories
						.iter()
						.any(|Category| Each.Category.Label() == *Category)
				})
				.map(|Each| Each.Bytes)
				.sum();

			Ok(vec![Total])
		},
	}
}

fn Require_Path<'A>(
	Row: &::PerformanceCore::Model::Benchmark,

	Path: Option<&'A std::path::Path>,
) -> Result<&'A std::path::Path, String> {
	Path.ok_or_else(|| {
		format!(
			"{}: a trace path is required for source `{}`",
			Row.ID,
			Row.Source.As_Str()
		)
	})
}

/// One span or event decoded from an OTLP trace payload.
struct OTLP_Span {
	Name: String,

	Start_Nanos: u64,

	End_Nanos: u64,

	Attributes: BBTreeMap<String, String>,
}

impl OTLP_Span {
	/// Span wall time in whole milliseconds.
	fn Duration_Milliseconds(&self) -> u64 {
		self.End_Nanos.saturating_sub(self.Start_Nanos) / 1_000_000
	}
}

/// Parses one OTLP JSON trace file (one or more concatenated `resourceSpans`
/// documents) into its spans and events.
fn Parse_OTLP_Spans(At: &std::path::Path) -> Result<Vec<OTLP_Span>, String> {
	let Text = Hosted::File::Reads::Read::Fn(At)
		.map_err(|Why| format!("OTLP trace {}: {Why}", At.display()))?;

	let Stream = serde_json::Deserializer::from_str(&Text)
		.into_iter::<serde_json::Value>();

	let mut Out: Vec<OTLP_Span> = Vec::new();

	for Document in Stream {
		let Value = Document
			.map_err(|Why| format!("OTLP trace {}: {Why}", At.display()))?;

		let Some(Resource_Spans) =
			Value.get("resourceSpans").and_then(serde_json::Value::as_array)
		else {
			continue;
		};

		for Resource in Resource_Spans {
			let Some(Scope_Spans) = Resource
				.get("scopeSpans")
				.and_then(serde_json::Value::as_array)
			else {
				continue;
			};

			for Scope in Scope_Spans {
				let Some(Spans) =
					Scope.get("spans").and_then(serde_json::Value::as_array)
				else {
					continue;
				};

				for Span in Spans {
					let Some(Name) =
						Span.get("name").and_then(serde_json::Value::as_str)
					else {
						return Err(format!(
							"OTLP trace {}: span without a name",
							At.display()
						));
					};

					let Start_Nanos =
						Parse_OTLP_Nanos(Span.get("startTimeUnixNano"))
							.ok_or_else(|| {
								format!(
									"OTLP trace {}: span `{Name}` has no startTimeUnixNano",
									At.display()
								)
							})?;

					let End_Nanos =
						Parse_OTLP_Nanos(Span.get("endTimeUnixNano"))
							.ok_or_else(|| {
								format!(
									"OTLP trace {}: span `{Name}` has no endTimeUnixNano",
									At.display()
								)
							})?;

					let mut Attributes: BBTreeMap<String, String> =
						BBTreeMap::new();

					if let Some(Entries) = Span
						.get("attributes")
						.and_then(serde_json::Value::as_array)
					{
						for Entry in Entries {
							let Some(Key) = Entry
								.get("key")
								.and_then(serde_json::Value::as_str)
							else {
								continue;
							};

							if let Some(Value) = Entry
								.get("value")
								.and_then(OTLP_Attribute_Value)
							{
								Attributes.insert(Key.to_string(), Value);
							}
						}
					}

					Out.push(OTLP_Span {
						Name: Name.to_string(),

						Start_Nanos,

						End_Nanos,

						Attributes,
					});
				}
			}
		}
	}

	if Out.is_empty() {
		return Err(format!("OTLP trace {} has no spans", At.display()));
	}

	Ok(Out)
}

/// Reads one OTLP `AnyValue` string, integer, double or boolean as text.
fn OTLP_Attribute_Value(Value: &serde_json::Value) -> Option<String> {
	for Key in ["stringValue", "intValue", "doubleValue", "boolValue"] {
		match Value.get(Key) {
			Some(serde_json::Value::String(Text)) => return Some(Text.clone()),

			Some(serde_json::Value::Number(Number)) => {
				return Some(Number.to_string());
			},

			Some(serde_json::Value::Bool(Flag)) => {
				return Some(Flag.to_string());
			},

			_ => {},
		}
	}

	None
}

/// Parses an OTLP nanosecond timestamp carried as a decimal string or number.
fn Parse_OTLP_Nanos(Value: Option<&serde_json::Value>) -> Option<u64> {
	match Value? {
		serde_json::Value::String(Text) => Text.trim().parse::<u64>().ok(),

		serde_json::Value::Number(Number) => {
			Number
				.as_u64()
				.or_else(|| Number.as_f64().map(|Each| Each.max(0.0) as u64))
		},

		_ => None,
	}
}

/// Sorted start timestamps of every span/event addressed by `Point`.
fn Select_Starts(
	Spans: &[OTLP_Span],

	Point: ::PerformanceCore::Model::OTLP_Point,
) -> Vec<u64> {
	let mut Starts: Vec<u64> = match Point {
		::PerformanceCore::Model::OTLP_Point::Session_Start => {
			let Name = Common::Generated::TelemetrySchema::SessionStartName(
				Common::Telemetry::Tier::TelemetryTier::Mountain.AsStr(),
			);

			Spans
				.iter()
				.filter(|Span| Span.Name == Name)
				.map(|Span| Span.Start_Nanos)
				.collect()
		},

		::PerformanceCore::Model::OTLP_Point::Lifecycle_Phase(Phase) => {
			let Event_Name = Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID();

			let Attribute = Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase;

			Spans
				.iter()
				.filter(|Span| {
					Span.Name == Event_Name
						&& Span.Attributes.get(Attribute).map(String::as_str)
							== Some(Phase)
				})
				.map(|Span| Span.Start_Nanos)
				.collect()
		},
	};

	Starts.sort_unstable();

	Starts
}

/// Parse a `YYYY-MM-DD HH:MM:SS[.fff]` log timestamp to Unix milliseconds.
fn Parse_Timestamp_Millis(Text: &str) -> Result<i64, String> {
	let Trimmed = Text.trim();

	for Format in ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%d %H:%M:%S"] {
		if let Ok(Parsed) =
			chrono::NaiveDateTime::parse_from_str(Trimmed, Format)
		{
			return Ok(Parsed.and_utc().timestamp_millis());
		}
	}

	Err(format!("unparseable log timestamp `{Trimmed}`"))
}

use bbtree::unsync::BBTreeMap;
