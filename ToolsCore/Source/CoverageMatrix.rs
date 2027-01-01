//! # ToolsCore::CoverageMatrix: verify the derived tables of the coverage matrix
//!
//! ## Contract
//!
//! - `Documentation/GitHub/VSCode-API-Coverage-Matrix.md` carries a `Coverage
//!   summary` section whose counts are derived from the per-operation tables in
//!   section 1. Recomputes those counts from the rows and compares them with
//!   the summary, so an edit to a row cannot leave the summary stale.
//! - `--Fix` rewrites the derived numbers in the two summary tables, the
//!   operation count in the summary prose and the fact/certificate-derived
//!   section 6 gap register rows; every other line is preserved.
//! - `--Fix` is keyed by `Hosted::Stage::Cache`
//!   (`maintain-coverage-matrix`/`fix`) with the semantic generator version,
//!   output selector, current file digest, the
//!   Registry/Ownership/WorkspaceTopology/Dependency metadata digest and the
//!   upstream-fact/derived-row gap-register digest. A verified hit skips
//!   evaluation and writing; a changed file or metadata edit misses, repairs
//!   the derived tables through `Hosted::File::WriteChanged` and records the
//!   verified file digest. Non-`--Fix` runs and `Check` stay uncached and
//!   read-only. `--Fix` decisions publish into
//!   `Performance::Metrics::Documentation`.
//! - Validates the status vocabulary, per-row shape, duplicate operations
//!   inside a namespace group, the top-level status table, the namespace table
//!   and the prose operation count.
//! - Validates the section 6 gap register against typed rows derived from the
//!   Rest `Store::Upstream::VSCodeAPI` fact and the Maintain derived `Surface`,
//!   `Protocol` and `ReactorConformanceCertificate` rows; `--Fix` rewrites that
//!   table from the derived rows. No second JSON or derived gap table is
//!   written.
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `coverage-matrix`) runs the default matrix read-only.
//!
//! ## Limits
//!
//! - Does not verify that the per-operation behavioral status claims in section
//!   1 match the implementation; only the derived summary tables and the
//!   fact/certificate-derived gap register are verified.
//! - Writes only with `--Fix`.
//!
//! Because: derived summary counts drift silently when only a row is edited.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// The default coverage matrix path below the Land root.
pub const MATRIX: &str = "Documentation/GitHub/VSCode-API-Coverage-Matrix.md";

/// Semantic generator identity of the `--Fix` refresh stage; bump only when the
/// derived-count refresh behavior changes.
pub const Generator: &str = "Maintain.Tools.CoverageMatrix@3";

/// `Working (always undefined)` folds into `Working (limits)` in the namespace
/// table, as the matrix note beside the table says.
const FOLDED_INTO_LIMITS: &str = "Working (always undefined)";

/// One Markdown table row.
struct TableRow {
	Cells: Vec<String>,

	Line: usize,
}

/// One Markdown table with its header line and exclusive end line.
struct Table {
	Header: Vec<String>,

	HeaderLine: usize,

	Rows: Vec<TableRow>,

	EndLine: usize,
}

/// One operation row in section 1.
struct GroupRow {
	Line: usize,

	Operation: String,

	Primary: String,

	Status: String,
}

/// One `###` namespace group in section 1.
struct Group {
	Display: String,

	Key: String,

	Rows: Vec<GroupRow>,
}

/// The per-group derived counts, measured in Container units (1 operation = 1
/// C).
struct GroupCounts {
	Limits: ContainerCount,

	Operations: ContainerCount,

	Partial: ContainerCount,

	Unrepresentable: Vec<(String, ContainerCount)>,

	Working: ContainerCount,
}

impl GroupCounts {
	/// Coverage ratio of the group: Working Containers / Operations Containers.
	#[allow(dead_code)]
	pub(super) fn Coverage(&self) -> ContainerRatio {
		ContainerRatio::Coverage(self.Working, self.Operations)
	}
}

/// The full evaluation of one matrix file.
struct Evaluation {
	Path: PathBuf,

	Eol: String,

	Lines: Vec<String>,

	Vocabulary: Vec<String>,

	Groups: Vec<Group>,

	Counts: BBTreeMap<String, ContainerCount>,

	Total: ContainerCount,

	Errors: Vec<String>,

	Drifts: Vec<String>,

	StatusTable: Option<Table>,

	NamespaceTable: Option<Table>,

	TotalLine: Option<usize>,

	GapTable: Option<Table>,

	GapExpected: Vec<Vec<String>>,

	GapDerived: bool,
}

/// Check the default coverage matrix and return the shared report.
///
/// Registered as `coverage-matrix` by `Validate::Registry`.
pub fn Check(Root: &Path) -> ::ValidateModel::Report::Report {
	use ::ValidateModel::Report::Report;

	let mut Report = Report::New("coverage-matrix");

	let Evaluation = Evaluate_At(Root, &Root.join(MATRIX));

	for Error in &Evaluation.Errors {
		Report.Error(Error, "");
	}

	for Drift in &Evaluation.Drifts {
		Report.Error(Drift, "");
	}

	if Evaluation.Errors.is_empty() && Evaluation.Drifts.is_empty() {
		Report.Pass(
			&format!(
				"Coverage matrix is consistent: {} operations across {} namespace groups.",
				Evaluation.Total.0,
				Evaluation.Groups.len()
			),
			"",
		);
	}

	Report
}

/// The current semantic input digest of the `--Fix` refresh slot for one matrix
/// path (file digest, output selector, generator, metadata digest and the
/// upstream-fact/derived-row gap-register digest).
pub fn Expected_Input_Digest(Root: &Path, Path: &Path) -> Option<String> {
	let File_Digest = Hosted::Digest::File::Fn(Path).ok()?;

	let At = ::TemplateCore::Stage::At(Root, Path);

	let Metadata = ::TemplateCore::Stage::Metadata_Digest(Root);

	Some(Hosted::Stage::Digest_Parts(&[
		"land.coverage-matrix-fix/3",
		Generator,
		&At,
		&File_Digest,
		&Metadata,
		&GapRegister::Input_Digest(Root)
			.unwrap_or_else(|| String::from("<missing>")),
	]))
}

/// Verify one coverage matrix file read-only: structural errors and derived
/// count drifts are refused; answers `(operations, namespace groups)`.
///
/// # Errors
///
/// Returns the structural errors or derived-count drifts of the matrix.
pub fn Verify_Path(Path: &Path) -> Result<(usize, usize), String> {
	let Evaluation = Evaluate(Path);

	if !Evaluation.Errors.is_empty() {
		return Err(Evaluation.Errors.join("; "));
	}

	if !Evaluation.Drifts.is_empty() {
		return Err(Evaluation.Drifts.join("; "));
	}

	Ok((Evaluation.Total.0 as usize, Evaluation.Groups.len()))
}

/// Verify one coverage matrix file against its Rest facts and Maintain
/// derived rows; structural errors, summary drifts and gap-register drifts are
/// refused. A missing knowledge store keeps the structural checks only.
///
/// # Errors
///
/// Returns the structural errors or derived-table drifts of the matrix.
pub fn Verify_At(Root: &Path, Path: &Path) -> Result<(usize, usize), String> {
	let Evaluation = Evaluate_At(Root, Path);

	if !Evaluation.Errors.is_empty() {
		return Err(Evaluation.Errors.join("; "));
	}

	if !Evaluation.Drifts.is_empty() {
		return Err(Evaluation.Drifts.join("; "));
	}

	Ok((Evaluation.Total.0 as usize, Evaluation.Groups.len()))
}

/// Run the `CoverageMatrix` operation; returns the process exit code.
pub fn Run(Root: &Path, Matrix: Option<PathBuf>, Fix: bool) -> i32 {
	let Path = match Matrix {
		Some(Path) => {
			if Path.is_absolute() {
				Path
			} else {
				std::env::current_dir()
					.unwrap_or_else(|_| PathBuf::from("."))
					.join(Path)
			}
		},

		None => Root.join(MATRIX),
	};

	let At = ::TemplateCore::Stage::At(Root, &Path);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Cache = if Fix {
		Expected_Input_Digest(Root, &Path).map(|Input| {
			let Configuration =
				::Generator::Provenance::Digest::Configuration_Digest(&[
					("stage", "maintain-coverage-matrix"),
					("path", At.as_str()),
				]);

			Hosted::Stage::Cache::Identity::New(
				"maintain-coverage-matrix",
				"fix",
				Generator,
			)
			.With_Input(&Input)
			.With_Configuration(&Configuration)
		})
	} else {
		None
	};

	let mut Cache_Status = Hosted::Stage::Cache_Status::Uncached;

	let mut Cache_Why = Hosted::Stage::Why_Rebuilt::Always_Run;

	if let Some(Identity) = &Cache {
		let Decision =
			Hosted::Stage::Cache::Probe(&Manager, Identity, |Outputs| {
				Hosted::Stage::Cache::Files_Current_At(Root, Outputs)
			});

		Cache_Status = Decision.Cache();

		Cache_Why = Decision.Why();

		if let Hosted::Stage::Cache::Probe::Hit(_) = Decision {
			Record_Fix_Metrics(Cache_Status, Cache_Why, false);

			println!(
				"Coverage matrix is consistent (cached): {}",
				Path.display()
			);

			return 0;
		}
	}

	let Evaluation = Evaluate_At(Root, &Path);

	if !Evaluation.Errors.is_empty() {
		for Error in &Evaluation.Errors {
			eprintln!("error: {Error}");
		}

		eprintln!(
			"\nCoverage matrix has {} structural error(s); nothing was written.",
			Evaluation.Errors.len()
		);

		if Fix {
			Record_Fix_Metrics(Cache_Status, Cache_Why, false);
		}

		return 1;
	}

	if Evaluation.Drifts.is_empty() {
		if Fix {
			if let Some(Identity) = &Cache {
				Record_Fix(&Manager, Root, Identity, &At, &Path);
			}

			Record_Fix_Metrics(Cache_Status, Cache_Why, false);
		}

		println!(
			"Coverage matrix is consistent: {} operations across {} namespace groups.",
			Evaluation.Total.0,
			Evaluation.Groups.len()
		);

		return 0;
	}

	for Drift in &Evaluation.Drifts {
		eprintln!("drift: {Drift}");
	}

	if !Fix {
		eprintln!(
			"\nCoverage matrix has {} drift(s). Run with --Fix to regenerate the derived summary tables.",
			Evaluation.Drifts.len()
		);

		return 1;
	}

	let mut Lines = Evaluation.Lines.clone();

	let mut Replacements: Vec<(usize, usize, Vec<String>)> = Vec::new();

	if let Some(Table) = &Evaluation.StatusTable {
		Replacements.push((
			Table.HeaderLine,
			Table.EndLine,
			Render(
				&Table.Header,
				&Evaluation
					.Vocabulary
					.iter()
					.filter(|Status| {
						Evaluation
							.Counts
							.get(*Status)
							.copied()
							.unwrap_or(ContainerCount::Zero())
							.0
							> 0
					})
					.map(|Status| {
						vec![
							Status.clone(),
							Evaluation
								.Counts
								.get(Status)
								.copied()
								.unwrap_or(ContainerCount::Zero())
								.0
								.to_string(),
						]
					})
					.collect::<Vec<_>>(),
			),
		));
	}

	if let Some(Table) = &Evaluation.NamespaceTable {
		Replacements.push((
			Table.HeaderLine,
			Table.EndLine,
			Render(
				&Table.Header,
				&Evaluation
					.Groups
					.iter()
					.map(|Group| {
						let Expected =
							GroupCounts(Group, &Evaluation.Vocabulary);

						vec![
							Group.Display.clone(),
							Expected.Operations.0.to_string(),
							Expected.Working.0.to_string(),
							Expected.Limits.0.to_string(),
							Expected.Partial.0.to_string(),
						]
					})
					.collect::<Vec<_>>(),
			),
		));
	}

	if let Some(Line) = Evaluation.TotalLine {
		let TotalPattern = Hosted::Regex::Compile::Fn(r"\((\d+) operations\)")
			.expect("total regex is valid");

		let Replaced = TotalPattern
			.replace(
				&Lines[Line],
				format!("({} operations)", Evaluation.Total.0).as_str(),
			)
			.to_string();

		Replacements.push((Line, Line + 1, vec![Replaced]));
	}

	if Evaluation.GapDerived {
		if let Some(Table) = &Evaluation.GapTable {
			Replacements.push((
				Table.HeaderLine,
				Table.EndLine,
				Render(&Table.Header, &Evaluation.GapExpected),
			));
		}
	}

	Replacements.sort_by(|Left, Right| Right.0.cmp(&Left.0));

	for (From, To, NewLines) in Replacements {
		Lines.splice(From..To, NewLines);
	}

	if let Err(Cause) =
		Hosted::File::WriteChanged::Fn(&Path, &Lines.join(&Evaluation.Eol))
	{
		eprintln!("error: {}: {Cause}", Path.display());

		Record_Fix_Metrics(Cache_Status, Cache_Why, false);

		return 1;
	}

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

	if let Some(Identity) = &Cache {
		Record_Fix(&Manager, Root, Identity, &At, &Path);
	}

	Record_Fix_Metrics(Cache_Status, Cache_Why, true);

	println!(
		"Updated {}: fixed {} drift(s) ({} operations across {} namespace groups).",
		Path.display(),
		Evaluation.Drifts.len(),
		Evaluation.Total.0,
		Evaluation.Groups.len()
	);

	0
}

/// Publish one `--Fix` cache decision into the shared documentation metrics.
fn Record_Fix_Metrics(
	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Changed: bool,
) {
	::PerformanceDocumentation::Record(
		::PerformanceDocumentation::Kind::Coverage_Matrix_Fix,
		Cache,
		Why,
		Changed,
	);
}

/// Record the verified fixed matrix file for the `--Fix` refresh slot.
fn Record_Fix(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &Path,

	Identity: &Hosted::Stage::Cache::Identity,

	At: &str,

	Path: &Path,
) {
	let Ok(Digest) = Hosted::Digest::File::Fn(Path) else {
		return;
	};

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At: At.to_string(), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Tools.CoverageMatrix",
		Identity,
		&Output_Digest,
		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record(Manager, Root, Identity, &Marker);
}

/// Evaluate one matrix file: structural errors, drift messages and derived
/// counts.
fn Evaluate(Path: &Path) -> Evaluation { Evaluate_Inner(None, Path) }

/// Evaluate one matrix against the Rest facts and Maintain derived rows.
fn Evaluate_At(Root: &Path, Path: &Path) -> Evaluation {
	Evaluate_Inner(Some(Root), Path)
}

fn Evaluate_Inner(Root: Option<&Path>, Path: &Path) -> Evaluation {
	let mut Evaluation = Evaluation {
		Path: Path.to_path_buf(),

		Eol: String::from("\n"),

		Lines: Vec::new(),

		Vocabulary: Vec::new(),

		Groups: Vec::new(),

		Counts: BBTreeMap::new(),

		Total: ContainerCount::Zero(),

		Errors: Vec::new(),

		Drifts: Vec::new(),

		StatusTable: None,

		NamespaceTable: None,

		TotalLine: None,

		GapTable: None,

		GapExpected: Vec::new(),

		GapDerived: false,
	};

	let Text = match Hosted::Scan::File::Text(Path) {
		Ok(Text) => Text,

		Err(Cause) => {
			Evaluation.Errors.push(format!("{}: {Cause}", Path.display()));

			return Evaluation;
		},
	};

	Evaluation.Eol = match Text.contains("\r\n") {
		true => "\r\n".to_string(),

		false => "\n".to_string(),
	};

	Evaluation.Lines = match Evaluation.Eol.as_str() {
		"\r\n" => Text.split("\r\n").map(String::from).collect(),

		_ => Text.split('\n').map(String::from).collect(),
	};

	let Lines = &Evaluation.Lines;

	let Some(Vocabulary) = Legend(Lines) else {
		Evaluation.Errors.push(
			"could not read the status vocabulary from `## Legend`".to_string(),
		);

		return Evaluation;
	};

	if Vocabulary.is_empty() {
		Evaluation.Errors.push(
			"could not read the status vocabulary from `## Legend`".to_string(),
		);

		return Evaluation;
	}

	Evaluation.Vocabulary = Vocabulary;

	let (Groups, OperationErrors) = Operations(Lines, &Evaluation.Vocabulary);

	Evaluation.Errors.extend(OperationErrors);

	Evaluation.Groups = Groups;

	Evaluation.Counts =
		StatusCounts(&Evaluation.Groups, &Evaluation.Vocabulary);

	Evaluation.Total = Evaluation
		.Groups
		.iter()
		.map(|Group| ContainerCount::New(Group.Rows.len() as u64))
		.sum();

	let Summary =
		FindSection(Lines, |Line| Line.starts_with("## Coverage summary"));

	let SummaryTables = match Summary {
		Some((Start, End)) => Tables(Lines, Start, End),

		None => Vec::new(),
	};

	Evaluation.StatusTable = SummaryTables
		.iter()
		.find(|Table| {
			Table.Header.len() == 2
				&& Table.Header[0] == "Status"
				&& Table.Header[1] == "Operations"
		})
		.map(CloneTable);

	Evaluation.NamespaceTable = SummaryTables
		.iter()
		.find(|Table| {
			Table.Header.len() == 5
				&& Table.Header[0] == "Namespace group"
				&& Table.Header[1] == "Operations"
		})
		.map(CloneTable);

	if Evaluation.StatusTable.is_none() {
		Evaluation.Errors.push(
			"`## Coverage summary` is missing the `| Status | Operations |` table"
				.to_string(),
		);
	}

	if Evaluation.NamespaceTable.is_none() {
		Evaluation.Errors.push(
			"`## Coverage summary` is missing the `| Namespace group | ... |` table"
				.to_string(),
		);
	}

	// Top-level status summary.
	if let Some(Table) = &Evaluation.StatusTable {
		let mut Listed: BBTreeMap<String, usize> = BBTreeMap::new();

		for Row in &Table.Rows {
			let Status = Clean(&Row.Cells[0]);

			let RawValue = Row.Cells.get(1).map(String::as_str).unwrap_or("");

			let Value = Integer(RawValue);

			if !Evaluation.Vocabulary.contains(&Status) {
				Evaluation.Errors.push(format!(
					"summary line {}: unknown status `{Status}`",
					Row.Line + 1
				));

				continue;
			}

			let Some(Value) = Value else {
				Evaluation.Errors.push(format!(
					"summary line {}: `{}` is not an operation count",
					Row.Line + 1,
					RawValue
				));

				continue;
			};

			if Listed.contains_key(&Status) {
				Evaluation.Errors.push(format!(
					"summary line {}: duplicate status `{Status}`",
					Row.Line + 1
				));

				continue;
			}

			Listed.insert(Status.clone(), Value);

			let Actual = Evaluation
				.Counts
				.get(&Status)
				.copied()
				.unwrap_or(ContainerCount::Zero());

			if Value != Actual.0 as usize {
				Evaluation.Drifts.push(format!(
					"status table: `{Status}` lists {Value}, section 1 has {}",
					Actual.0
				));
			}
		}

		for Status in &Evaluation.Vocabulary {
			let Actual = Evaluation
				.Counts
				.get(Status)
				.copied()
				.unwrap_or(ContainerCount::Zero());

			if Actual.0 > 0 && !Listed.contains_key(Status) {
				Evaluation.Drifts.push(format!(
					"status table: missing `{Status}` ({} in section 1)",
					Actual.0
				));
			}
		}
	}

	// Namespace-group summary.
	if let Some(Table) = &Evaluation.NamespaceTable {
		let mut Listed: BBTreeMap<String, (TableRow, Vec<usize>)> =
			BBTreeMap::new();

		for Row in &Table.Rows {
			let Key = Clean(&Row.Cells[0]);

			if Listed.contains_key(&Key) {
				Evaluation.Errors.push(format!(
					"summary line {}: duplicate namespace group `{Key}`",
					Row.Line + 1
				));

				continue;
			}

			let Values = Row
				.Cells
				.iter()
				.skip(1)
				.map(|Each| Integer(Each))
				.collect::<Vec<_>>();

			if Values.iter().any(|Each| Each.is_none()) {
				Evaluation.Errors.push(format!(
					"summary line {}: namespace counts must be integers",
					Row.Line + 1
				));

				continue;
			}

			Listed.insert(
				Key,
				(
					TableRow { Cells: Row.Cells.clone(), Line: Row.Line },
					Values.into_iter().flatten().collect(),
				),
			);
		}

		for Group in &Evaluation.Groups {
			let Expected = GroupCounts(Group, &Evaluation.Vocabulary);

			for (Status, Count) in &Expected.Unrepresentable {
				Evaluation.Errors.push(format!(
					"{}: {} row(s) with status `{Status}` have no column in the namespace table",

					Group.Key, Count.0
				));
			}

			let Some((_, Values)) = Listed.get(&Group.Key) else {
				Evaluation.Drifts.push(format!(
					"namespace table: missing group `{}`",
					Group.Key
				));

				continue;
			};

			let Want = [
				Expected.Operations,
				Expected.Working,
				Expected.Limits,
				Expected.Partial,
			];

			let Names =
				["Operations", "Working", "Working (limits)", "Partial"];

			for Column in 0..Want.len() {
				let ListedValue = Values.get(Column).copied().unwrap_or(0);

				if ListedValue != Want[Column].0 as usize {
					Evaluation.Drifts.push(format!(
						"namespace table: `{}` {} lists {ListedValue}, section 1 has {}",
						Group.Key, Names[Column], Want[Column].0
					));
				}
			}

			Listed.remove(&Group.Key);
		}

		for Key in Listed.keys().cloned().collect::<Vec<_>>() {
			Evaluation.Drifts.push(format!(
				"namespace table: group `{Key}` has no section in section 1"
			));
		}
	}

	// The prose operation count beside the summary.
	if let Some((Start, End)) = Summary {
		let TotalPattern = Hosted::Regex::Compile::Fn(r"\((\d+) operations\)")
			.expect("total regex is valid");

		for Index in Start..End {
			if let Some(Capture) = TotalPattern.captures(&Lines[Index]) {
				Evaluation.TotalLine = Some(Index);

				if Capture[1].parse::<u64>().unwrap_or(u64::MAX)
					!= Evaluation.Total.0
				{
					Evaluation.Drifts.push(format!(
						"summary prose: lists {} operations, section 1 has {}",
						&Capture[1], Evaluation.Total.0
					));
				}

				break;
			}
		}
	}

	Evaluate_Gap_Register(Root, &mut Evaluation);

	Evaluation
}

/// Clone a table for the evaluation result.
fn CloneTable(Table: &Table) -> Table {
	Table {
		Header: Table.Header.clone(),

		HeaderLine: Table.HeaderLine,

		Rows: Table
			.Rows
			.iter()
			.map(|Row| TableRow { Cells: Row.Cells.clone(), Line: Row.Line })
			.collect(),

		EndLine: Table.EndLine,
	}
}

/// Validate the section 6 gap register against the typed rows derived from
/// Rest facts and Maintain derived rows/certificates.
fn Evaluate_Gap_Register(Root: Option<&Path>, Evaluation: &mut Evaluation) {
	let Some(Root) = Root else {
		return;
	};

	let Table = FindSection(&Evaluation.Lines, |Line| {
		Line.starts_with("## 6. Gap register")
	})
	.and_then(|(Start, End)| {
		Tables(&Evaluation.Lines, Start, End).into_iter().find(|Table| {
			Table.Header.len() == 3
				&& Table.Header[0] == "Status"
				&& Table.Header[1] == "Item"
				&& Table.Header[2] == "Detail"
		})
	})
	.map(|Table| CloneTable(&Table));

	let Derived = GapRegister::Derive(Root);

	let mut Errors: Vec<String> = Vec::new();

	let mut Drifts: Vec<String> = Vec::new();

	match Derived {
		Ok(Some(Rows)) => {
			let Expected = GapRegister::Render(&Rows);

			match &Table {
				None => {
					Errors.push(String::from(
						"`## 6. Gap register` is missing the `| Status | Item | Detail |` table",
					))
				},

				Some(Table) => {
					let mut Seen: BBTreeSet<String> = BBTreeSet::new();

					for Row in &Table.Rows {
						if Row.Cells.len() != 3 {
							Errors.push(format!(
								"gap register line {}: row must have Status, Item and Detail",
								Row.Line + 1
							));

							continue;
						}

						let Status = Clean(&Row.Cells[0]);

						if !Evaluation.Vocabulary.contains(&Status) {
							Errors.push(format!(
								"gap register line {}: unknown status `{Status}`",
								Row.Line + 1
							));
						}

						let Item = Clean(&Row.Cells[1]);

						if Item.is_empty() {
							Errors.push(format!(
								"gap register line {}: empty item",
								Row.Line + 1
							));
						} else if !Seen.insert(Item.clone()) {
							Errors.push(format!(
								"gap register line {}: duplicate item `{Item}`",
								Row.Line + 1
							));
						}
					}

					let Actual: Vec<Vec<String>> = Table
						.Rows
						.iter()
						.map(|Row| Row.Cells.clone())
						.collect();

					Drifts.extend(GapRegister::Compare(&Actual, &Expected));

					Evaluation.GapTable = Some(CloneTable(Table));

					Evaluation.GapExpected = Expected;

					Evaluation.GapDerived = true;
				},
			}
		},

		Ok(None) => {
			if let Some(Table) = &Table {
				for Row in &Table.Rows {
					if Row.Cells.len() != 3 {
						Errors.push(format!(
							"gap register line {}: row must have Status, Item and Detail",
							Row.Line + 1
						));
					}
				}

				Evaluation.GapTable = Some(CloneTable(Table));
			}
		},

		Err(Cause) => Errors.push(format!("gap register: {Cause}")),
	}

	Evaluation.Errors.extend(Errors);

	Evaluation.Drifts.extend(Drifts);
}

/// Split one Markdown table row into trimmed cells.
fn Cells(Line: &str) -> Vec<String> {
	let mut Trimmed = Line.trim();

	if let Some(Rest) = Trimmed.strip_prefix('|') {
		Trimmed = Rest;
	}

	if let Some(Rest) = Trimmed.strip_suffix('|') {
		Trimmed = Rest;
	}

	Trimmed.split('|').map(|Cell| Cell.trim().to_string()).collect()
}

/// Whether every cell is a Markdown table separator (`:?-+:?`).
fn IsSeparator(Cells: &[String]) -> bool {
	!Cells.is_empty()
		&& Cells.iter().all(|Cell| {
			let Compact = Cell
				.chars()
				.filter(|Each| !Each.is_whitespace())
				.collect::<String>();

			if Compact.is_empty() {
				return false;
			}

			let Trimmed = Compact.strip_prefix(':').unwrap_or(&Compact);

			let Trimmed = Trimmed.strip_suffix(':').unwrap_or(Trimmed);

			!Trimmed.is_empty() && Trimmed.chars().all(|Each| Each == '-')
		})
}

/// Strip inline code ticks and surrounding whitespace.
fn Clean(Cell: &str) -> String { Cell.replace('`', "").trim().to_string() }

/// Find a `##` section from its heading line to the next `## ` heading.
fn FindSection<F: Fn(&str) -> bool>(
	Lines: &[String],

	Pattern: F,
) -> Option<(usize, usize)> {
	let Start = Lines.iter().position(|Line| Pattern(Line))?;

	let mut End = Lines.len();

	for Index in Start + 1..Lines.len() {
		if Lines[Index].starts_with("## ") {
			End = Index;

			break;
		}
	}

	Some((Start, End))
}

/// Collect every Markdown table in `Lines[From..To)`.
fn Tables(Lines: &[String], From: usize, To: usize) -> Vec<Table> {
	let mut Found = Vec::new();

	let mut Index = From;

	while Index < To {
		if !Lines[Index].trim().starts_with('|') {
			Index += 1;

			continue;
		}

		let HeaderLine = Index;

		let Header = Cells(&Lines[Index]);

		Index += 1;

		if Index < To && IsSeparator(&Cells(&Lines[Index])) {
			Index += 1;
		}

		let mut Rows = Vec::new();

		while Index < To && Lines[Index].trim().starts_with('|') {
			Rows.push(TableRow { Cells: Cells(&Lines[Index]), Line: Index });

			Index += 1;
		}

		Found.push(Table { EndLine: Index, Header, HeaderLine, Rows });
	}

	Found
}

/// The status vocabulary from the `## Legend` table.
fn Legend(Lines: &[String]) -> Option<Vec<String>> {
	let (Start, End) =
		FindSection(Lines, |Line| Line.starts_with("## Legend"))?;

	let Table = Tables(Lines, Start, End).into_iter().find(|Table| {
		Table.Header.len() >= 2
			&& Table.Header[0] == "Status"
			&& Table.Header[1] == "Meaning"
	})?;

	Some(Table.Rows.iter().map(|Row| Clean(&Row.Cells[0])).collect())
}

/// Parse section 1: one group per `###` heading, one `Operation` table per
/// group.
fn Operations(
	Lines: &[String],

	Vocabulary: &[String],
) -> (Vec<Group>, Vec<String>) {
	let mut Errors = Vec::new();

	let mut Groups: Vec<Group> = Vec::new();

	let Some((Start, End)) =
		FindSection(Lines, |Line| Line.starts_with("## 1. "))
	else {
		Errors
			.push("could not find the `## 1.` operations section".to_string());

		return (Groups, Errors);
	};

	let mut GroupIndex: Option<usize> = None;

	let mut Index = Start + 1;

	while Index < End {
		let Line = &Lines[Index];

		if let Some(Rest) = Line.strip_prefix("### ") {
			let Display =
				Rest.split('\u{2001}').next().unwrap_or("").trim().to_string();

			let Key = Clean(&Display);

			Groups.push(Group { Display, Key, Rows: Vec::new() });

			GroupIndex = Some(Groups.len() - 1);

			Index += 1;

			continue;
		}

		if !Line.trim().starts_with('|') {
			Index += 1;

			continue;
		}

		let Header = Cells(Line);

		let TableLine = Index;

		Index += 1;

		if Index < End && IsSeparator(&Cells(&Lines[Index])) {
			Index += 1;
		}

		while Index < End && Lines[Index].trim().starts_with('|') {
			let RowCells = Cells(&Lines[Index]);

			let Where = format!("line {}", Index + 1);

			if Header[0] == "Operation" {
				match GroupIndex {
					None => {
						Errors.push(format!(
							"{Where}: operation table before any heading"
						));
					},

					Some(GroupPosition) => {
						if RowCells.len() != Header.len() {
							Errors.push(format!(
								"{Where}: expected {} cells, found {}",
								Header.len(),
								RowCells.len()
							));
						} else {
							let Operation = Clean(&RowCells[0]);

							let Status = RowCells
								.get(2)
								.map(|Each| Clean(Each))
								.unwrap_or_default();

							if Operation.is_empty() {
								Errors.push(format!(
									"{Where}: empty Operation cell"
								));
							}

							if !Vocabulary.contains(&Status) {
								Errors.push(format!(
									"{Where}: status `{Status}` is not in the Legend status table"
								));
							}

							let Group = &mut Groups[GroupPosition];

							if Group
								.Rows
								.iter()
								.any(|Existing| Existing.Operation == Operation)
							{
								Errors.push(format!(
									"{Where}: duplicate operation `{Operation}` in {}",
									Group.Key
								));
							}

							Group.Rows.push(GroupRow {
								Line: Index,

								Operation,

								Primary: RowCells
									.get(1)
									.map(|Each| Clean(Each))
									.unwrap_or_default(),

								Status,
							});
						}
					},
				}
			}

			Index += 1;
		}

		if Header.first().map(|Each| Each.as_str()) != Some("Operation") {
			let GroupLabel = GroupIndex
				.and_then(|Position| Groups.get(Position))
				.map(|Group| Group.Key.clone())
				.unwrap_or_else(|| "section 1".to_string());

			Errors.push(format!(
				"line {}: expected an `Operation` table under {GroupLabel}",
				TableLine + 1
			));
		}
	}

	(Groups, Errors)
}

/// Counts initialised to zero for every status in the vocabulary.
fn ZeroCounts(Vocabulary: &[String]) -> BBTreeMap<String, ContainerCount> {
	Vocabulary
		.iter()
		.map(|Status| (Status.clone(), ContainerCount::Zero()))
		.collect()
}

/// Status totals across every group.
fn StatusCounts(
	Groups: &[Group],

	Vocabulary: &[String],
) -> BBTreeMap<String, ContainerCount> {
	let mut Counts = ZeroCounts(Vocabulary);

	for Group in Groups {
		for Row in &Group.Rows {
			*Counts
				.entry(Row.Status.clone())
				.or_insert(ContainerCount::Zero()) += ContainerCount::One();
		}
	}

	Counts
}

/// Derived counts for one namespace group.
fn GroupCounts(Group: &Group, Vocabulary: &[String]) -> GroupCounts {
	let mut Counts = ZeroCounts(Vocabulary);

	for Row in &Group.Rows {
		*Counts.entry(Row.Status.clone()).or_insert(ContainerCount::Zero()) +=
			ContainerCount::One();
	}

	let Representable =
		["Working", "Partial", "Working (limits)", FOLDED_INTO_LIMITS];

	let Unrepresentable = Counts
		.iter()
		.filter(|(Status, Count)| {
			Count.0 > 0 && !Representable.contains(&Status.as_str())
		})
		.map(|(Status, Count)| (Status.clone(), *Count))
		.collect::<Vec<_>>();

	GroupCounts {
		Limits: Counts
			.get("Working (limits)")
			.copied()
			.unwrap_or(ContainerCount::Zero())
			+ Counts
				.get(FOLDED_INTO_LIMITS)
				.copied()
				.unwrap_or(ContainerCount::Zero()),

		Operations: ContainerCount::New(Group.Rows.len() as u64),

		Partial: Counts
			.get("Partial")
			.copied()
			.unwrap_or(ContainerCount::Zero()),

		Unrepresentable,

		Working: Counts
			.get("Working")
			.copied()
			.unwrap_or(ContainerCount::Zero()),
	}
}

/// Parse a non-negative integer cell.
fn Integer(Cell: &str) -> Option<usize> {
	if Cell.is_empty() || !Cell.chars().all(|Each| Each.is_ascii_digit()) {
		return None;
	}

	Cell.parse::<usize>().ok()
}

/// The display width of one cell: Unicode scalar count.
fn DisplayWidth(Value: &str) -> usize { Value.chars().count() }

/// Render one aligned Markdown table (header, separator, rows).
fn Render(Header: &[String], Rows: &[Vec<String>]) -> Vec<String> {
	let Widths = Header
		.iter()
		.enumerate()
		.map(|(Column, Cell)| {
			let mut MutWidth = DisplayWidth(Cell);

			for Row in Rows {
				MutWidth = MutWidth.max(DisplayWidth(
					Row.get(Column).map(|Each| Each.as_str()).unwrap_or(""),
				));
			}

			MutWidth
		})
		.collect::<Vec<_>>();

	let Format = |Row: &[String]| -> String {
		let Cells = Header
			.iter()
			.enumerate()
			.map(|(Column, _)| {
				let Cell =
					Row.get(Column).map(|Each| Each.as_str()).unwrap_or("");

				format!(
					"{Cell}{}",
					" ".repeat(
						Widths[Column].saturating_sub(DisplayWidth(Cell))
					)
				)
			})
			.collect::<Vec<_>>()
			.join(" | ");

		format!("| {Cells} |")
	};

	let mut Lines = vec![
		Format(Header),
		format!(
			"| {} |",
			Widths
				.iter()
				.map(|Width| "-".repeat(*Width))
				.collect::<Vec<_>>()
				.join(" | ")
		),
	];

	for Row in Rows {
		Lines.push(Format(Row));
	}

	Lines
}

#[cfg(test)]
#[path = "CoverageMatrix/Tests.rs"]
mod Tests;

mod GapRegister;

use Common::Notice::{ContainerCount, ContainerRatio};
