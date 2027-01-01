//! # ToolsCore::CoverageMatrix: generate and verify the coverage matrix from rows
//!
//! ## Contract
//!
//! - `Documentation/GitHub/VSCode-API-Coverage-Matrix.md` carries a hand-authored
//!   preamble above `## Table of Contents`; every line from `## Table of
//!   Contents` through the link definitions is rendered from rows by
//!   `CoverageMatrix::Render::Document` (table of contents, dual-track routing,
//!   legend, coverage summary, sections 1-7, related documentation and every
//!   link definition). No hand-authored table, status, count or row is trusted
//!   from the document.
//! - `Run --Fix` replaces the generated body with a fresh rendering and writes
//!   it through `Hosted::File::WriteChanged`; `--Fix`, `Check` and `Verify_At`
//!   compare the current body with the fresh rendering and report a drift when
//!   any line differs. `--Fix` is keyed by `Hosted::Stage::Cache`
//!   (`maintain-coverage-matrix`/`fix`) with the semantic generator version,
//!   output selector, current file digest, the
//!   Registry/Ownership/WorkspaceTopology/Dependency metadata digest and the
//!   upstream-fact/derived-row gap-register digest. A verified hit skips
//!   evaluation and writing; non-`--Fix` runs and `Check` stay uncached and
//!   read-only. `--Fix` decisions publish into `Performance::Metrics::Documentation`.
//! - Status vocabulary: section 1 status maps from the effective `Derived.Surface`
//!   provider to the closed `Common::Surface::State::Implementation` label; the
//!   legend, the coverage summary tables and the gap register read the same
//!   closed labels. Section 7 classes are the closed `FeatureCoverage::Model::
//!   CoverageClass` labels.
//! - Validates the structural shape of the body (every section heading and link
//!   definition present) read-only; when a root is given, the body must equal
//!   the fresh rendering from the rows and the gap register.
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `coverage-matrix`) runs the default matrix verification read-only.
//! - A missing knowledge store, fact or derived row kind is a loud error naming
//!   the owner to run; an absent projection is never an empty consistent matrix.
//!
//! ## Limits
//!
//! - Renders the generated body only; the preamble above `## Table of Contents`
//!   stays hand-authored and is preserved by `--Fix`.
//! - Writes only with `--Fix`.
//!
//! Because: derived tables, statuses and counts drift silently when only a row
//! is edited, and a truncated document must fail loudly instead of skipping the
//! missing sections.

use std::path::{Path, PathBuf};

/// The default coverage matrix path below the Land root.
pub const MATRIX:&str = "Documentation/GitHub/VSCode-API-Coverage-Matrix.md";

/// Semantic generator identity of the `--Fix` refresh stage; bump only when the
/// generated body rendering changes.
pub const Generator:&str = "Maintain.Tools.CoverageMatrix@4";

/// The section headings every generated body must carry.
const Sections:&[&str] = &[
	"## Dual-track routing",

	"## Legend",

	"## Coverage summary",

	"## 1. Top-level namespaces",

	"## 2. Domain-grouped primary matrix",

	"## 3. Extension-host protocol",

	"## 4. Native acceleration",

	"## 5. Verification",

	"## 6. Gap register",

	"## 7. Feature/capability matrix",

	"## Related Documentation",
];

/// The full evaluation of one matrix file.
struct Evaluation {
	Path:PathBuf,

	Eol:String,

	Lines:Vec<String>,

	Toc_Index:Option<usize>,

	Rendered:Option<Vec<String>>,

	Operations:usize,

	Groups:usize,

	Errors:Vec<String>,

	Drifts:Vec<String>,
}

/// Check the default coverage matrix and return the shared report.
///
/// Registered as `coverage-matrix` by `Validate::Registry`.
pub fn Check(Root:&Path) -> ::ValidateModel::Report::Report {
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
				"Coverage matrix is generated from rows: {} operations across {} namespace groups.",
				Evaluation.Operations, Evaluation.Groups
			),

			"",
		);
	}

	Report
}

/// The current semantic input digest of the `--Fix` refresh slot for one matrix
/// path (file digest, output selector, generator, metadata digest and the
/// upstream-fact/derived-row gap-register digest).
pub fn Expected_Input_Digest(Root:&Path, Path:&Path) -> Option<String> {
	let File_Digest = Hosted::Digest::File::Fn(Path).ok()?;

	let At = ::TemplateCore::Stage::At(Root, Path);

	let Metadata = ::TemplateCore::Stage::Metadata_Digest(Root);

	Some(Hosted::Stage::Digest_Parts(&[
		"land.coverage-matrix-fix/4",

		Generator,

		&At,

		&File_Digest,

		&Metadata,

		&GapRegister::Input_Digest(Root)
			.unwrap_or_else(|| String::from("<missing>")),
	]))
}

/// Verify one coverage matrix file read-only: structural errors only (no
/// knowledge store is consulted).
///
/// # Errors
///
/// Returns the structural errors of the matrix.
pub fn Verify_Path(Path:&Path) -> Result<(usize, usize), String> {
	let Evaluation = Evaluate(Path);

	if !Evaluation.Errors.is_empty() {
		return Err(Evaluation.Errors.join("; "));
	}

	if !Evaluation.Drifts.is_empty() {
		return Err(Evaluation.Drifts.join("; "));
	}

	Ok((Evaluation.Operations, Evaluation.Groups))
}

/// Verify one coverage matrix file against its Rest facts and Maintain derived
/// rows; the generated body must equal the fresh rendering and the gap
/// register. A missing store, fact or derived row kind is an error.
///
/// # Errors
///
/// Returns the structural errors or generated-body drifts of the matrix.
pub fn Verify_At(Root:&Path, Path:&Path) -> Result<(usize, usize), String> {
	let Evaluation = Evaluate_At(Root, Path);

	if !Evaluation.Errors.is_empty() {
		return Err(Evaluation.Errors.join("; "));
	}

	if !Evaluation.Drifts.is_empty() {
		return Err(Evaluation.Drifts.join("; "));
	}

	Ok((Evaluation.Operations, Evaluation.Groups))
}

/// Run the `CoverageMatrix` operation with pre-computed FeatureCore Core and ServicePlan; returns the process exit code.
pub fn Run_With_Core(
	Root:&Path,
	Matrix:Option<PathBuf>,
	Fix:bool,
	Core:&::FeatureCore::Model::Core,
	Service_Plan:&[::FeatureCore::ServicePlan::ServicePlanRow],
) -> i32 {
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
				"Coverage matrix is current (cached): {}",
				Path.display()
			);

			return 0;
		}
	}

	let Evaluation = Evaluate_With_Core(Root, &Path, Core, Service_Plan);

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
			"Coverage matrix is current: {} operations across {} namespace groups.",
			Evaluation.Operations, Evaluation.Groups
		);

		return 0;
	}

	for Drift in &Evaluation.Drifts {
		eprintln!("drift: {Drift}");
	}

	if !Fix {
		eprintln!(
			"\nCoverage matrix has {} drift(s). Run with --Fix to regenerate the generated body from rows.",
			Evaluation.Drifts.len()
		);

		return 1;
	}

	let (Some(Toc_Index), Some(Rendered)) =
		(Evaluation.Toc_Index, Evaluation.Rendered.clone())
	else {
		eprintln!(
			"error: coverage matrix has no `{}` anchor; nothing was written.",
			Render::Toc_Heading
		);

		return 1;
	};

	let mut Lines:Vec<String> = Evaluation.Lines[..Toc_Index].to_vec();

	Lines.extend(Rendered);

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
		Evaluation.Operations,
		Evaluation.Groups
	);

	0
}

/// Publish one `--Fix` cache decision into the shared documentation metrics.
fn Record_Fix_Metrics(
	Cache:Hosted::Stage::Cache_Status,

	Why:Hosted::Stage::Why_Rebuilt,

	Changed:bool,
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
	Manager:&Hosted::Cache::Manager::Manager,

	Root:&Path,

	Identity:&Hosted::Stage::Cache::Identity,

	At:&str,

	Path:&Path,
) {
	let Ok(Digest) = Hosted::Digest::File::Fn(Path) else {
		return;
	};

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At:At.to_string(), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Tools.CoverageMatrix",

		Identity,

		&Output_Digest,

		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record(Manager, Root, Identity, &Marker);
}

/// Evaluate one matrix file: structural errors only, without a root.
fn Evaluate(Path:&Path) -> Evaluation { Evaluate_Inner(None, Path, None, None) }

/// Evaluate one matrix against the Rest facts and Maintain derived rows.
fn Evaluate_At(Root:&Path, Path:&Path) -> Evaluation {
	Evaluate_Inner(Some(Root), Path, None, None)
}

/// Evaluate with pre-computed FeatureCore Core and ServicePlan.
pub fn Evaluate_With_Core(Root:&Path, Path:&Path, Core:&::FeatureCore::Model::Core, Service_Plan:&[::FeatureCore::ServicePlan::ServicePlanRow]) -> Evaluation {
	Evaluate_Inner(Some(Root), Path, Some(Core), Some(Service_Plan))
}

fn Evaluate_Inner(
	Root:Option<&Path>,
	Path:&Path,
	Core:Option<&::FeatureCore::Model::Core>,
	Service_Plan:Option<&[::FeatureCore::ServicePlan::ServicePlanRow]>,
) -> Evaluation {
	let mut Evaluation = Evaluation {
		Path:Path.to_path_buf(),

		Eol:String::from("\n"),

		Lines:Vec::new(),

		Toc_Index:None,

		Rendered:None,

		Operations:0,

		Groups:0,

		Errors:Vec::new(),

		Drifts:Vec::new(),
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

	let Some(Toc_Index) = Lines
		.iter()
		.position(|Line| Line.starts_with(Render::Toc_Heading))
	else {
		Evaluation.Errors.push(format!(
			"coverage matrix has no `{}` anchor; run `Maintain Tools CoverageMatrix --Fix`",
			Render::Toc_Heading
		));

		return Evaluation;
	};

	Evaluation.Toc_Index = Some(Toc_Index);

	let Body = &Lines[Toc_Index..];

	for Heading in Sections {
		if !Body.iter().any(|Line| Line.trim_end() == *Heading) {
			Evaluation.Errors.push(format!(
				"coverage matrix is missing section `{Heading}`; run `Maintain Tools CoverageMatrix --Fix`"
			));
		}
	}

	for Element in Render::Elements {
		let Definition = format!("[{Element}]:");

		if !Body.iter().any(|Line| Line.starts_with(&Definition)) {
			Evaluation.Errors.push(format!(
				"coverage matrix is missing the link definition `[{Element}]`; run `Maintain Tools CoverageMatrix --Fix`"
			));
		}
	}

	if Evaluation.Errors.len() > 8 {
		Evaluation.Errors.truncate(8);

		Evaluation
			.Errors
			.push(String::from("coverage matrix has further structural errors"));
	}

	if !Evaluation.Errors.is_empty() {
		return Evaluation;
	}

	let Some(Root) = Root else {
		return Evaluation;
	};

	match Render::Document(Root, Core, Service_Plan) {
		Ok(Document) => {
			Evaluation.Operations = Document.Operations;

			Evaluation.Groups = Document.Groups;

			let Expected = Document.Lines.clone();

			let Trimmed = |Lines:&[String]| -> Vec<String> {
				let mut Out:Vec<String> = Lines.to_vec();

				while Out.last().map(|Line| Line.trim().is_empty()).unwrap_or(false) {
					Out.pop();
				}

				Out
			};

			let Expected = Trimmed(&Expected);

			let Actual = Trimmed(Body);

			if Actual != Expected {
				let First = Actual
					.iter()
					.zip(Expected.iter())
					.position(|(Left, Right)| Left != Right);

				let At = First.unwrap_or(Actual.len().min(Expected.len()));

				let Found = Actual.get(At).cloned().unwrap_or_default();

				let Want = Expected.get(At).cloned().unwrap_or_default();

				Evaluation.Drifts.push(format!(
					"coverage matrix body is stale: {} generated line(s) vs {} current line(s); first difference at line {}: expected `{}`, found `{}`; run `Maintain Tools CoverageMatrix --Fix`",
					Expected.len(),
					Actual.len(),
					Toc_Index + At + 1,
					Truncate(&Want, 120),
					Truncate(&Found, 120)
				));
			}

			Evaluation.Rendered = Some(Document.Lines);
		},

		Err(Cause) => {
			Evaluation.Errors.push(format!("coverage matrix rows: {Cause}"));
		},
	}

	Evaluation
}

fn Truncate(Text:&str, Limit:usize) -> String {
	if Text.chars().count() <= Limit {
		Text.to_string()
	} else {
		format!("{}...", Text.chars().take(Limit).collect::<String>())
	}
}

/// The display width of one cell: Unicode scalar count.
fn DisplayWidth(Value:&str) -> usize { Value.chars().count() }

/// Render one aligned Markdown table (header, separator, rows).
pub(super) fn Render(Header:&[String], Rows:&[Vec<String>]) -> Vec<String> {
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

mod Render;