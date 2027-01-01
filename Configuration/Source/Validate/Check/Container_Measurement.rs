//! # Validate::Check::Container_Measurement: Container single-unit measurement, coverage, fulfillment, impact, capacity and budget gates
//!
//! ## Contract
//!
//! - Canonical measurement owner: the domain-neutral `Carrier` crate
//!   (`Substrate/Carrier`, `MeasureModel`, `SchemaModel`, `MeasureRowModel`)
//!   defines the Carrier/Container algebra, the Container-typed measurement
//!   value types and the canonical measurement Container rows
//!   (`ContainerMeasurement`, `ContainerCoverage`, `ContainerFulfillment`,
//!   `ContainerImpact`, `ContainerProgress`, `ContainerCapacity`,
//!   `ContainerBudget`, `ContainerQuota`, `ContainerCost`,
//!   `ContainerScoreRow`); `Common::Notice` re-exports them (`pub use
//!   Carrier::*`).
//! - Required canonical symbols: the Carrier/Container set, the Placeholder
//!   set, the measurement value types (`ContainerUnit`, `ContainerCount`,
//!   `ContainerWeight`, `ContainerRatio`, `ContainerDimension`,
//!   `ContainerQuantity`, `ContainerMeasure`, `ContainerRange`/`Span`/`Window`,
//!   `ContainerDelta`/`Diff`/`ChangeSet`, `ContainerRate`, `ContainerScore`,
//!   `ContainerSample`/`Series`/`Histogram`/`Distribution`), the canonical
//!   measurement rows and `MeasurementRowFields`.
//! - The gate consumes the canonical measurement algebra directly: rows are
//!   built through the validated `MeasureRowModel::New_*` constructors and
//!   re-checked through `MeasureRowModel::Validate_Measurement_Algebra`; no
//!   local measurement row type, dimension string or raw counter exists in this
//!   validator.
//! - `ContainerDimension` is the closed dimension family `Count`, `Weight`,
//!   `Coverage`, `Fulfillment`, `Impact`, `Progress`, `Capacity`, `Budget`,
//!   `Quota`, `Cost`, `Score`, `Rate`, `Span`, `Delta`; every label must be
//!   present in the canonical owner.
//! - Ratio dimensions reject a zero denominator and double counting; `Impact`
//!   stays within the total Containers; `Capacity`/`Budget`/`Quota` stay within
//!   the allowance; `Cost` requires positive weight; `Score` is finite within
//!   0..=100.
//! - No parallel measurement root: duplicate definitions of a canonical
//!   measurement symbol (more than one owner file) fail closed and count
//!   against the zero parallel root budget.
//! - Counter scan covers all Elements and Substrate (`Element`, `Substrate`),
//!   classifies measurement-like names
//!   (Measurement/Coverage/Fulfillment/Impact/Progress/Capacity/Budget/
//!   Quota/Score/Metric/RateRow/Counter/Counts/Counters/Report/Snapshot/Stats/
//!   Selection) and fails closed on any raw usize/u64/u32 counter field except
//!   the explicitly typed `Mechanism_Snapshot_Rows` mechanism/wire snapshot
//!   allowlist (each with rationale).
//! - Closed dimensions are checked through the canonical
//!   `ContainerDimension::Enum::ALL` family and the single Container unit; no
//!   lexical enum-label scan exists.
//! - Registered in `Validate/Check.rs` and `Registry::Validators`; covered by
//!   the generated VerificationMatrix coverage row `container-measurement`;
//!   negative controls live in the module tests
//!   (`NegativeControlRejectsInvalidMeasurementRows`,
//!   `NegativeControlRejectsAdHocCounterRowAndViolatedLaw`).
//!
//! ## Limits
//!
//! - Static source scan of the canonical owners plus pure typed measurement-row
//!   algebra; no compile, regeneration or runtime probe.

/// Canonical directories scanned for the Carrier/Container and measurement
/// owners.
const Canonical_Roots: &[&str] =
	&["Substrate", "Element/Common/Configuration/Source"];

/// Canonical Carrier/Container, Placeholder and measurement symbols that must
/// exist.
pub const Required_Symbols: &[&str] = &[
	"Carrier",
	"Container",
	"Sort",
	"Entity",
	"Kind",
	"Link",
	"Facet",
	"Channel",
	"Placeholder",
	"PlaceholderState",
	"Universe",
	"Nest",
	"Atom",
	"ContainerUnit",
	"ContainerCount",
	"ContainerWeight",
	"ContainerRatio",
	"ContainerDimension",
	"ContainerQuantity",
	"ContainerMeasure",
	"ContainerRange",
	"ContainerSpan",
	"ContainerWindow",
	"ContainerDelta",
	"ContainerDiff",
	"ContainerChangeSet",
	"ContainerRate",
	"ContainerScore",
	"ContainerSample",
	"ContainerSeries",
	"ContainerHistogram",
	"ContainerDistribution",
	"ContainerMeasurement",
	"ContainerCoverage",
	"ContainerFulfillment",
	"ContainerImpact",
	"ContainerProgress",
	"ContainerCapacity",
	"ContainerBudget",
	"ContainerQuota",
	"ContainerCost",
	"ContainerScoreRow",
	"MeasurementRowFields",
];

/// Maximum canonical measurement symbol count before the capacity gate fails.
const Capacity_Allowance: u64 = 512;

/// Re-checks canonical measurement Container rows through the single algebra
/// owner.
pub fn Check_Measurement_Rows(Rows: &[ContainerMeasurement]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	for Row in Rows {
		if let Err(Why) = Validate_Measurement_Algebra(&Row.Body) {
			Errors.push(format!(
				"container-measurement: {}: {Why}",
				Row.NoticeID
			));
		}
	}

	Errors
}

/// Formats a covered/required Container ratio summary.
pub fn Coverage_Summary(Covered: u64, Required: u64) -> String {
	format!("{Covered}/{Required} C")
}

/// One measurement-like struct field that uses a raw counter instead of
/// ContainerCount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterRow {
	/// Repository-relative source path.
	pub Path: String,

	/// Struct name.
	pub Struct: String,

	/// Field name.
	pub Field: String,

	/// Raw field type.
	pub Type: String,
}

/// Validates one CounterRow: path, struct, field and type are required.
pub fn Validate_Counter_Row(Body: &CounterRow) -> Result<(), String> {
	if Body.Path.trim().is_empty()
		|| Body.Struct.trim().is_empty()
		|| Body.Field.trim().is_empty()
		|| Body.Type.trim().is_empty()
	{
		return Err(String::from(
			"measurement-counter-row: Path, Struct, Field and Type are required",
		));
	}

	Ok(())
}

// Canonical MeasurementCounterRow Container kind (`Body = CounterRow`).
Common::Define_Notice_Kind!(
	CounterRowKind,
	"MeasurementCounterRow",
	CounterRow,
	Columns = ["Path", "Struct", "Field", "Type"],
	Validate = Validate_Counter_Row
);

/// Canonical Container row for one measurement counter finding.
pub type CounterRowContainer = Common::Notice::Row<CounterRowKind>;

impl CounterRow {
	/// Wraps this counter finding as one canonical Container row.
	pub fn As_Container(&self) -> CounterRowContainer {
		CounterRowContainer::From_Body(
			format!(
				"MeasurementCounterRow:{}:{}:{}",
				self.Path, self.Struct, self.Field
			),
			self.clone(),
		)
	}
}

/// Enforces that measurement-like row structs outside the canonical owner use
/// ContainerCount/ContainerMeasure.
pub fn Check_Counter_Rows(Rows: &[CounterRow]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	for Row in Rows {
		if matches!(Row.Type.as_str(), "usize" | "u64" | "u32") {
			Errors.push(format!(
				"container-measurement: {}.{} field `{}:{}` is an ad-hoc raw counter; use ContainerCount/ContainerMeasure or fold the row into the canonical Carrier measurement owner",

				Row.Path, Row.Struct, Row.Field, Row.Type
			));
		}
	}

	Errors
}

/// Scans measurement-like struct definitions for raw usize/u64/u32 counter
/// fields.
pub fn Scan_Counter_Rows(Files: &[SourceFile]) -> Vec<CounterRow> {
	let mut Out: Vec<CounterRow> = Vec::new();

	for File in Files {
		if Is_Generated(&File.Text)
			|| Is_Test_Path(&File.Relative)
			|| File.Relative.starts_with("Substrate/Carrier/")
		{
			continue;
		}

		let mut Struct_Name: Option<String> = None;

		let mut Depth: usize = 0;

		for Line in File.Text.lines() {
			let Trimmed = Line.trim();

			if Struct_Name.is_none() {
				if let Some(Rest) = Trimmed.strip_prefix("pub struct ") {
					let Name: String = Rest
						.chars()
						.take_while(|Each| {
							Each.is_ascii_alphanumeric() || *Each == '_'
						})
						.collect();

					if Measurement_Like(&Name)
						&& !Trimmed.contains(';')
						&& !Is_Mechanism_Snapshot(&File.Relative, &Name)
					{
						Depth = Trimmed
							.matches('{')
							.count()
							.saturating_sub(Trimmed.matches('}').count());

						Struct_Name = Some(Name);
					}
				}

				continue;
			}

			if let Some(Rest) = Trimmed.strip_prefix("pub ") {
				if let Some((Field, Type_Part)) = Rest.split_once(':') {
					let Field_Name = Field.trim();

					let Type_Text =
						Type_Part.trim().trim_end_matches(',').trim();

					if matches!(Type_Text, "usize" | "u64" | "u32")
						&& !Field_Name.contains('(')
					{
						if let Some(Name) = &Struct_Name {
							Out.push(CounterRow {
								Path: File.Relative.clone(),
								Struct: Name.clone(),
								Field: Field_Name.to_string(),
								Type: Type_Text.to_string(),
							});
						}
					}
				}
			}

			Depth = Depth + Trimmed.matches('{').count();

			Depth = Depth.saturating_sub(Trimmed.matches('}').count());

			if Depth == 0 {
				Struct_Name = None;
			}
		}
	}

	Out
}

/// Whether a struct name denotes a
/// measurement/count/coverage/impact/capacity/budget row.
fn Measurement_Like(Name: &str) -> bool {
	[
		"Measurement",
		"Coverage",
		"Fulfillment",
		"Impact",
		"Progress",
		"Capacity",
		"Budget",
		"Quota",
		"Score",
		"Metric",
		"RateRow",
		"Counter",
		"Counts",
		"Counters",
		"Report",
		"Snapshot",
		"Stats",
		"Selection",
	]
	.iter()
	.any(|Token| Name.contains(Token))
}

/// One explicitly classified mechanism/wire snapshot row: path, struct and
/// rationale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mechanism_Snapshot_Row {
	/// Repository-relative source path.
	pub Path: &'static str,

	/// Struct name.
	pub Struct: &'static str,

	/// Why this row is an operational mechanism projection, not a measurement
	/// Container.
	pub Rationale: &'static str,
}

/// Mechanism/wire snapshot rows explicitly classified as operational mechanism
/// projections, not Container measurement rows. Every other measurement-like
/// struct with a raw usize/u64/u32 counter fails closed; an unclassified new
/// row must be converted to ContainerCount or added here with a rationale.
///
/// - Hosted cache/scan/execution/debounce snapshots are mechanism counters
///   owned by the shared operational primitives (`Hosted::Cache::Metrics`,
///   `Hosted::Scan::Metrics`, `Hosted::Execution::Metrics`,
///   `Hosted::Debounce::Stats`) and serialized at the wire boundary.
/// - `Performance::Metrics` report rows (`Selection`, `Selection_Row`,
///   `Test_Selection`) are the serde JSON/JSONL wire report projection over
///   those Hosted mechanism snapshots.
/// - `Reactor::Job::Snapshot` and `Reactor::Routing::{ObservationReport,
///   EndpointStats, PlanReport}` are point-in-time mechanism view rows over the
///   job broker and routing ledger; their cumulative lifecycle counters stay
///   owned by the single-owner mechanism state.
/// - Mountain runtime/UI/CLI snapshot rows and `ValidateModel`/`Scenario`
///   report counts and `Store::Upstream::FactSnapshot` are wire/UI/CLI
///   projections over mechanism state.
pub const Mechanism_Snapshot_Rows: &[Mechanism_Snapshot_Row] = &[
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Cache/Metrics.rs",

		Struct: "Snapshot",

		Rationale: "Hosted cache mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Cache/Metrics.rs",

		Struct: "Shard_Snapshot",

		Rationale: "Hosted cache shard mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Cache/Stats.rs",

		Struct: "Snapshot",

		Rationale: "Hosted cache statistics mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Scan/Metrics.rs",

		Struct: "Snapshot",

		Rationale: "Hosted scan mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Execution/Metrics.rs",

		Struct: "LaneSnapshot",

		Rationale: "Hosted execution lane mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Execution/Metrics.rs",

		Struct: "Snapshot",

		Rationale: "Hosted execution mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Hosted/Source/Debounce/Stats.rs",

		Struct: "Stats",

		Rationale: "Hosted debounce mechanism statistics",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Maintain/Configuration/Source/Performance/Metrics.rs",

		Struct: "Selection",

		Rationale: "Performance selection JSON/JSONL wire report projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Maintain/Configuration/Source/Performance/Metrics.rs",

		Struct: "Selection_Row",

		Rationale: "Performance selection row wire report projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Maintain/Configuration/Source/Performance/Metrics.rs",

		Struct: "Test_Selection",

		Rationale: "Performance test selection wire report projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Reactor/Source/Job/Snapshot.rs",

		Struct: "Snapshot",

		Rationale: "Reactor job broker point-in-time mechanism view",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Reactor/Source/Routing/ObservationReport.rs",

		Struct: "ObservationReport",

		Rationale: "Reactor routing observation point-in-time mechanism view",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Reactor/Source/Routing/EndpointStats.rs",

		Struct: "EndpointStats",

		Rationale: "Reactor routing endpoint point-in-time mechanism view",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Reactor/Source/Routing/PlanReport.rs",

		Struct: "PlanReport",

		Rationale: "Reactor routing plan point-in-time mechanism view",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/PendingSnapshot.rs",

		Struct: "PendingSnapshot",

		Rationale: "Mountain debug reactor pending mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Snapshot.rs",

		Struct: "Snapshot",

		Rationale: "Mountain source-control process mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Mountain/Configuration/Source/RunTime/Lifecycle/Snapshot.rs",

		Struct: "Snapshot",

		Rationale: "Mountain runtime lifecycle mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/Snapshot.rs",

		Struct: "Snapshot",

		Rationale: "Mountain search reactor mechanism snapshot",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Mountain/Configuration/Source/IPC/ReactorObservation/Report.rs",

		Struct: "Report",

		Rationale: "Mountain reactor observation CLI report projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Maintain/ValidateModel/Source/Report.rs",

		Struct: "Counts",

		Rationale: "ValidateModel report counts wire projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Element/Maintain/Scenario/Source/Report.rs",

		Struct: "Report",

		Rationale: "Scenario runner report wire projection",
	},
	Mechanism_Snapshot_Row {
		Path: "Substrate/Store/Source/Upstream/FactSnapshot.rs",

		Struct: "FactSnapshotTable",

		Rationale: "Store upstream fact snapshot wire projection",
	},
];

/// Whether one struct is a typed mechanism/wire snapshot projection excluded
/// from the Container measurement rule.
pub fn Is_Mechanism_Snapshot(Path: &str, Struct: &str) -> bool {
	Mechanism_Snapshot_Rows
		.iter()
		.any(|Each| Each.Path == Path && Each.Struct == Struct)
}

/// Records one validated canonical measurement row or reports its algebra
/// refusal.
fn Record(
	Out: &mut Report::Report,

	Result: Result<ContainerMeasurement, ContainerMeasureError>,
) -> Option<ContainerMeasurement> {
	match Result {
		Ok(Row) => Some(Row),

		Err(Why) => {
			Out.Error("measurement-algebra", &Why.to_string());

			None
		},
	}
}

/// Runs the Container measurement, coverage, fulfillment, impact, capacity and
/// budget gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("container-measurement");

	let Filter = |Relative: &str| {
		!Is_Test_Path(Relative)
			&& (Relative.contains("Carrier")
				|| Relative.contains("Container")
				|| Relative.contains("Ontology")
				|| Relative.contains("Notice")
				|| Relative.contains("Measure")
				|| Relative.contains("Placeholder"))
	};

	let Files = match Read_Tree(&Root, Canonical_Roots, &Filter) {
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	let mut Defined: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Reexported: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Parallel_Roots: u64 = 0;

	for Symbol in Required_Symbols {
		let Owners = Owners_Of(&Files, Symbol);

		if Owners.is_empty() {
			Out.Error(
				"canonical-measurement",

				&format!(
					"missing canonical definition `{Symbol}` in the domain-neutral Substrate/Common Carrier/Container core"
				),
			);
		} else {
			Defined.insert(*Symbol);

			if Owners.len() > 1 {
				Parallel_Roots += 1;

				Out.Error(
					"parallel-measurement-root",
					&format!(
						"`{Symbol}` is defined in {} owners ({}); keep one canonical owner",
						Owners.len(),
						Owners.join(", ")
					),
				);
			}
		}

		if Any_Reexports(&Files, Symbol) {
			Reexported.insert(*Symbol);
		}
	}

	let Closed_Dimensions_Hold = ContainerDimension::Enum::ALL
		.iter()
		.all(|Dimension| Dimension.Unit() == ContainerUnit::One());

	if !Closed_Dimensions_Hold {
		Out.Error(
			"closed-dimension",
			"every closed ContainerDimension must use the single Container unit (1 C)",
		);
	}

	let Common_Notice = Files.iter().any(|Each| {
		Each.Relative.ends_with("Element/Common/Configuration/Source/Notice.rs")
			&& Required_Symbols
				.iter()
				.any(|Symbol| Reexports(&Each.Text, Symbol))
	});

	if !Common_Notice {
		Out.Error(
			"canonical-reexport",

			"Common::Notice does not re-export the Substrate Carrier/Container measurement core",
		);
	}

	let Required_Count = Required_Symbols.len() as u64;

	let Defined_Count = Defined.len() as u64;

	let Covered_Count = Required_Symbols
		.iter()
		.filter(|Symbol| {
			Defined.contains(*Symbol) || Reexported.contains(*Symbol)
		})
		.count() as u64;

	let Affected_Count = Covered_Count;

	let Required_Containers = ContainerCount::New(Required_Count);

	let Covered_Containers = ContainerCount::New(Covered_Count);

	let Fulfilled_Containers = ContainerCount::New(Defined_Count);

	let Affected_Containers = ContainerCount::New(Affected_Count);

	let Score_Value = if Required_Count == 0 {
		0.0
	} else {
		(Covered_Count as f64 / Required_Count as f64) * 100.0
	};

	let mut Rows: Vec<ContainerMeasurement> = Vec::new();

	for Result in [
		New_Coverage(
			"container-measurement:coverage",
			Covered_Containers,
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Fulfillment(
			"container-measurement:fulfillment",
			Fulfilled_Containers,
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Progress(
			"container-measurement:progress",
			Covered_Containers,
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Impact(
			"container-measurement:impact",
			Affected_Containers,
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Capacity(
			"container-measurement:capacity",
			Fulfilled_Containers,
			ContainerCount::New(Capacity_Allowance),
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Budget(
			"container-measurement:budget",
			ContainerCount::New(Parallel_Roots),
			ContainerCount::Zero(),
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Score_Row(
			"container-measurement:score",
			ContainerScore::New(Score_Value, ContainerWeight::New(1)),
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
	] {
		if let Some(Row) = Record(&mut Out, Result) {
			Rows.push(Row);
		}
	}

	let Row_Errors = Check_Measurement_Rows(&Rows);

	let Counter_Files =
		match Read_Tree(&Root, &["Element", "Substrate"], &|Relative: &str| {
			!Is_Test_Path(Relative)
				&& (Relative.contains("Measurement")
					|| Relative.contains("Coverage")
					|| Relative.contains("Fulfillment")
					|| Relative.contains("Impact")
					|| Relative.contains("Capacity")
					|| Relative.contains("Budget")
					|| Relative.contains("Quota")
					|| Relative.contains("Score")
					|| Relative.contains("Metric")
					|| Relative.contains("Provenance")
					|| Relative.contains("Performance")
					|| Relative.contains("Counters")
					|| Relative.contains("Report")
					|| Relative.contains("Snapshot")
					|| Relative.contains("Stats")
					|| Relative.contains("Selection"))
		}) {
			Ok(Files) => Files,

			Err(Why) => {
				Out.Error("readable", &Why);

				Vec::new()
			},
		};

	let Counter_Rows = Scan_Counter_Rows(&Counter_Files);

	let Counter_Errors = Check_Counter_Rows(&Counter_Rows);

	let Law_Rows = vec![
		Evaluate_Law(
			LawKind::Enum::CarrierOneOwnerPerElement,
			Parallel_Roots == 0,
			"one owner per canonical measurement symbol",
		)
		.unwrap_or_else(|Why| Violate_Law(Why.Law, &Why.Detail)),
		Evaluate_Law(
			LawKind::Enum::GraphMeasurementAdditivity,
			Row_Errors.is_empty() && Closed_Dimensions_Hold,
			"closed dimensions, Container units and additive counts",
		)
		.unwrap_or_else(|Why| Violate_Law(Why.Law, &Why.Detail)),
		Evaluate_Law(
			LawKind::Enum::GraphNoParallelRoots,
			Parallel_Roots == 0,
			"no parallel measurement root",
		)
		.unwrap_or_else(|Why| Violate_Law(Why.Law, &Why.Detail)),
		Evaluate_Law(
			LawKind::Enum::GraphCoverageMonotonicity,
			Covered_Count <= Required_Count && Defined_Count <= Required_Count,
			"Coverage/Fulfillment are ratios over the required Container set",
		)
		.unwrap_or_else(|Why| Violate_Law(Why.Law, &Why.Detail)),
	];

	for Violation in Evaluate_Law_Rows(&Law_Rows) {
		Out.Error("law-violation", &Violation.to_string());
	}

	for Error in Counter_Errors {
		Out.Error("ad-hoc-counter", &Error);
	}

	match Law_Coverage(&Law_Rows) {
		Ok(Coverage_Row) => {
			Out.Pass(
				"law-coverage",
				&format!(
					"{} of {} measurement laws hold ({} C)",
					Coverage_Row.Body.Ratio.Numerator.0,
					Coverage_Row.Body.Ratio.Denominator.0,
					Coverage_Row.Body.Count.0
				),
			)
		},

		Err(Why) => Out.Error("law-coverage", &Why.to_string()),
	}

	if Row_Errors.is_empty() && Out.Counts().Error == 0 {
		Out.Pass(
			"container-measurement",

			&format!(
				"Carrier/Container measurement core covers {} required Containers, {} defined, {} re-exported; canonical measurement rows and gates pass",

				Coverage_Summary(Covered_Count, Required_Count),

				Defined_Count,

				Reexported.len(),
			),
		);
	} else {
		for Error in Row_Errors {
			Out.Error("measurement-algebra", &Error);
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use Common::Notice::{ContainerQuota, ContainerRatio};

	use super::*;

	#[test]
	fn NegativeControlRejectsAdHocCounterRowAndViolatedLaw() {
		let Good = vec![CounterRow {
			Path: String::from("Substrate/Carrier/Source/MeasureRowModel.rs"),

			Struct: String::from("ContainerCoverage"),

			Field: String::from("Count"),

			Type: String::from("ContainerCount"),
		}];

		assert!(Check_Counter_Rows(&Good).is_empty());

		let Bad = vec![CounterRow {
			Path: String::from(
				"Element/Maintain/Configuration/Source/Provenance/Check.rs",
			),

			Struct: String::from("Coverage"),

			Field: String::from("Certificate"),

			Type: String::from("usize"),
		}];

		assert!(!Check_Counter_Rows(&Bad).is_empty());

		let Bad_Container = Bad[0].As_Container();

		assert!(Bad_Container.Validate().is_ok());

		assert!(Bad_Container.NoticeID.starts_with("MeasurementCounterRow:"));

		let Empty = CounterRow {
			Path: String::new(),

			Struct: String::new(),

			Field: String::new(),

			Type: String::new(),
		};

		assert!(Empty.As_Container().Validate().is_err());

		let Laws = vec![
			Hold_Law(LawKind::Enum::GraphAbsenceLaw, "witness"),
			Violate_Law(
				LawKind::Enum::GraphMeasurementAdditivity,
				"over-covered",
			),
		];

		assert!(!Evaluate_Law_Rows(&Laws).is_empty());

		assert!(
			Evaluate_Law(
				LawKind::Enum::GraphMeasurementAdditivity,
				true,
				"witness"
			)
			.is_ok()
		);

		assert!(
			Evaluate_Law(
				LawKind::Enum::GraphMeasurementAdditivity,
				false,
				"witness"
			)
			.is_err()
		);
	}

	#[test]
	fn NegativeControlRejectsInvalidMeasurementRows() {
		let Good = vec![
			New_Coverage(
				"coverage",
				ContainerCount::New(3),
				ContainerCount::New(4),
			)
			.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body))
			.expect("valid coverage"),
			New_Fulfillment(
				"fulfillment",
				ContainerCount::New(2),
				ContainerCount::New(4),
			)
			.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body))
			.expect("valid fulfillment"),
			New_Impact(
				"impact",
				ContainerCount::New(2),
				ContainerCount::New(4),
			)
			.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body))
			.expect("valid impact"),
			New_Capacity(
				"capacity",
				ContainerCount::New(4),
				ContainerCount::New(8),
			)
			.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body))
			.expect("valid capacity"),
			New_Budget(
				"budget",
				ContainerCount::New(0),
				ContainerCount::New(0),
			)
			.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body))
			.expect("valid budget"),
		];

		assert!(Check_Measurement_Rows(&Good).is_empty());

		assert!(
			New_Coverage(
				"over",
				ContainerCount::New(5),
				ContainerCount::New(4)
			)
			.is_err()
		);

		assert!(
			New_Fulfillment(
				"zero",
				ContainerCount::New(0),
				ContainerCount::New(0)
			)
			.is_err()
		);

		assert!(
			New_Budget("over", ContainerCount::New(1), ContainerCount::New(0))
				.is_err()
		);

		assert!(
			New_Capacity(
				"over",
				ContainerCount::New(9),
				ContainerCount::New(8)
			)
			.is_err()
		);

		assert!(
			New_Impact("over", ContainerCount::New(9), ContainerCount::New(4))
				.is_err()
		);

		assert!(
			New_Quota("over", ContainerCount::New(2), ContainerCount::New(1))
				.is_err()
		);

		assert!(
			New_Cost(
				"zero-weight",
				ContainerCount::New(1),
				ContainerWeight::New(0)
			)
			.is_err()
		);

		let mut Tampered = Good[0].clone();

		Tampered.Body.Ratio =
			ContainerRatio::New(ContainerCount::New(9), ContainerCount::New(4));

		assert!(!Check_Measurement_Rows(&[Tampered]).is_empty());
	}

	#[test]
	fn NegativeControlClassifiesMechanismSnapshotsAndRejectsUnlistedCounterRows()
	 {
		let Allowlisted = vec![SourceFile {
			Relative: String::from("Substrate/Hosted/Source/Cache/Metrics.rs"),

			Text: String::from("pub struct Snapshot {\n\tpub Hits:u64,\n}\n"),
		}];

		assert!(Scan_Counter_Rows(&Allowlisted).is_empty());

		let Unlisted = vec![SourceFile {
			Relative: String::from("Substrate/Hosted/Source/Cache/Invented.rs"),

			Text: String::from("pub struct Snapshot {\n\tpub Hits:u64,\n}\n"),
		}];

		let Rows = Scan_Counter_Rows(&Unlisted);

		assert_eq!(Rows.len(), 1);

		assert!(!Check_Counter_Rows(&Rows).is_empty());

		assert!(Is_Mechanism_Snapshot(
			"Substrate/Hosted/Source/Cache/Metrics.rs",
			"Snapshot"
		));

		assert!(!Is_Mechanism_Snapshot(
			"Substrate/Hosted/Source/Cache/Metrics.rs",
			"Invented"
		));
	}
}

use bbtree::unsync::BBTreeSet;
use Common::Notice::{
	ContainerCount,
	ContainerDimension,
	ContainerMeasureError,
	ContainerMeasurement,
	ContainerScore,
	ContainerUnit,
	ContainerWeight,
	Evaluate_Law,
	Evaluate_Law_Rows,
	Hold_Law,
	Law_Coverage,
	LawKind,
	New_Budget,
	New_Capacity,
	New_Cost,
	New_Coverage,
	New_Fulfillment,
	New_Impact,
	New_Progress,
	New_Quota,
	New_Score_Row,
	Validate_Measurement_Algebra,
	Violate_Law,
};
use ::ValidateModel::{Options, Report};

use super::Container_Scan::{
	Any_Reexports,
	Is_Generated,
	Is_Test_Path,
	Owners_Of,
	Read_Tree,
	Reexports,
	SourceFile,
};
