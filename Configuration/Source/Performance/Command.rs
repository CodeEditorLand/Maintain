//! # Performance::Command: the `Maintain Performance` verb
//!
//! ## Contract
//!
//! - `Fn(Sample, Baseline, Output, AcceptBaseline, Check, JSON, Plan, DryRun)`:
//!   - `--Plan`: prints the benchmark catalog and relative budgets; writes
//!     nothing.
//!   - `--Sample <Benchmark>[=<path>]` (repeatable): extracts samples from the
//!     existing trace owner for that benchmark (`size.*` rows read
//!     `crate::Ownership::Size::Collect::Report`; every other row requires a
//!     trace path), writes the evaluated report to `--Output` or
//!     `Target/performance/Report.json`, and with `--Check` fails on meaningful
//!     regressions.
//!   - `--AcceptBaseline`: writes the measured samples as the accepted
//!     `Target/performance/Baseline.json` report (or accepts the existing
//!     recorded report's measured samples when `--Sample` is omitted).
//!   - `--Check` without `--Sample`: re-evaluates the recorded report against
//!     the accepted baseline; a missing default report is not a failure.
//!   - `--DryRun`: evaluates and prints without writing; `--JSON` prints the
//!     machine-readable catalog or report.
//! - `MUST` use `Hosted::Stage::Budget::Report` for every report write/read and
//!   `Hosted::Stage::Budget::Policy` for every comparison; no absolute
//!   host-specific thresholds and no build/launch orchestration.
//!
//! ## Limits
//!
//! - Produces no traces: existing build/scenario/log/size owners produce them
//!   in the authorized verification phase (commands in `Performance::Contract`).

/// Run the `Maintain Performance` verb.
pub fn Fn(
	Sample:Vec<String>,

	Baseline:Option<std::path::PathBuf>,

	Output:Option<std::path::PathBuf>,

	AcceptBaseline:bool,

	Check:bool,

	JSON:bool,

	Plan:bool,

	DryRun:bool,
) -> Type<()> {
	let Root = Root::Fn::Fn()?;

	let Rows = super::Catalog::Rows();

	if Plan {
		Print_Plan(JSON);

		return Ok(());
	}

	let mut Values:std::collections::BTreeMap<String, Vec<u64>> = std::collections::BTreeMap::new();

	let mut Sources:std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();

	for Entry in &Sample {
		let (ID, Path_Text) = match Entry.split_once('=') {
			Some((Left, Right)) => (Left.trim(), Some(Right.trim())),

			None => (Entry.trim(), None),
		};

		let Row = super::Catalog::Find(ID).ok_or_else(|| {
			Enum::Refused(format!("unknown benchmark `{ID}`; run Performance --Plan"))
		})?;

		let Path = match Row.Source {
			super::Model::Source::Size_Report => None,

			_ => {
				let Some(Text) = Path_Text else {
					return Err(Enum::Refused(format!("--Sample {ID}=<path> needs a trace path")));
				};

				if Text.is_empty() {
					return Err(Enum::Refused(format!("--Sample {ID}=<path> has an empty path")));
				}

				Some(std::path::PathBuf::from(Text))
			},
		};

		let Extracted = super::Trace::Collect(&Root, Row, Path.as_deref())
			.map_err(Enum::Refused)?;

		Values.entry(Row.ID.to_string()).or_default().extend(Extracted);

		let Label = match &Path {
			Some(Each) => Each.display().to_string(),

			None => format!("Ownership::Size::Collect::Report({})", Root.display()),
		};

		Sources.entry(Row.ID.to_string()).or_default().push(Label);
	}

	let Baseline_Path = Baseline
		.clone()
		.unwrap_or_else(|| super::Contract::Join(&Root, super::Contract::Baseline_Path));

	let Output_Path = Output
		.clone()
		.unwrap_or_else(|| super::Contract::Join(&Root, super::Contract::Report_Path));

	let Explicit_Baseline = Baseline.is_some();

	let Baseline_Report = if Baseline_Path.exists() {
		Some(Hosted::Stage::Budget::Report::Read(&Baseline_Path).map_err(Enum::Refused)?)
	} else if Explicit_Baseline {
		return Err(Enum::Refused(format!("baseline report {} does not exist", Baseline_Path.display())));
	} else {
		None
	};

	if AcceptBaseline {
		let Measured = if !Values.is_empty() {
			super::Evaluate::Build_Samples(Rows, &Values, &Sources)
		} else if Output_Path.exists() {
			Hosted::Stage::Budget::Report::Read(&Output_Path).map_err(Enum::Refused)?.Measured
		} else {
			return Err(Enum::Refused(String::from("Performance --AcceptBaseline needs --Sample ... or an existing recorded report")));
		};

		let Baseline_Values = super::Evaluate::Sample_Map(&Measured);

		let Evaluations = super::Evaluate::Evaluate_Rows(Rows, &Baseline_Values, &Baseline_Values);

		let Report = Hosted::Stage::Budget::Report::New(
			Measured.clone(),
			Measured,
			Evaluations,
		);

		if !DryRun {
			Report.Write(&Baseline_Path).map_err(Enum::Refused)?;
		}

		Print_Report(&Report, JSON, &Baseline_Path, DryRun);

		return Ok(());
	}

	if !Values.is_empty() {
		let Measured = super::Evaluate::Build_Samples(Rows, &Values, &Sources);

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_default();

		let Report = super::Evaluate::Build_Report(Rows, Baseline_Samples, Measured);

		if !DryRun {
			Report.Write(&Output_Path).map_err(Enum::Refused)?;
		}

		Print_Report(&Report, JSON, &Output_Path, DryRun);

		if Check {
			super::Evaluate::Check(&Report).map_err(Enum::Refused)?;
		}

		return Ok(());
	}

	if Check {
		if !Output_Path.exists() {
			if Output.is_some() {
				return Err(Enum::Refused(format!("performance report {} does not exist", Output_Path.display())));
			}

			if JSON {
				println!("{}", serde_json::json!({"Schema":super::Contract::Schema, "Status":"no-recorded-report"}));
			} else {
				println!("performance: no recorded report at {}; run Performance --Sample ... first", Output_Path.display());
			}

			return Ok(());
		}

		let Report = Hosted::Stage::Budget::Report::Read(&Output_Path).map_err(Enum::Refused)?;

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_else(|| Report.Baseline.clone());

		let Evaluated = super::Evaluate::Build_Report(Rows, Baseline_Samples, Report.Measured);

		Print_Report(&Evaluated, JSON, &Output_Path, DryRun);

		super::Evaluate::Check(&Evaluated).map_err(Enum::Refused)?;

		return Ok(());
	}

	if Output_Path.exists() {
		let Report = Hosted::Stage::Budget::Report::Read(&Output_Path).map_err(Enum::Refused)?;

		Print_Report(&Report, JSON, &Output_Path, DryRun);
	} else {
		Print_Plan(JSON);
	}

	Ok(())
}

fn Print_Plan(JSON:bool) {
	if JSON {
		let Text = serde_json::to_string_pretty(&super::Catalog::Plan_JSON())
			.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");

		return;
	}

	println!("performance benchmarks (relative basis-point budgets):");

	for Row in super::Catalog::Rows() {
		println!(
			"{} dimension={} unit={} tolerance={}bp/{}bp minSamples={} source={} extract={} — {}",
			Row.ID,
			Row.Dimension.As_Str(),
			Row.Unit,
			Row.Regression_Basis_Points,
			Row.Improvement_Basis_Points,
			Row.Minimum_Samples,
			Row.Source.As_Str(),
			Row.Extract.Label(),
			Row.Title,
		);
	}
}

fn Print_Report(
	Report:&Hosted::Stage::Budget::Report,

	JSON:bool,

	Path:&std::path::Path,

	DryRun:bool,
) {
	if JSON {
		print!("{}", Report.Render_JSON());

		return;
	}

	println!(
		"performance report {} verdict={}{}",
		Path.display(),
		Report.Overall_Verdict().As_Str(),
		if DryRun { " (dry-run)" } else { "" },
	);

	if Report.Evaluations.is_empty() {
		println!("  no benchmark rows evaluated");

		return;
	}

	for Row in &Report.Evaluations {
		let Baseline = Hosted::Stage::Budget::Median(&Row.Baseline)
			.map(|Each| Each.to_string())
			.unwrap_or_else(|| String::from("-"));

		let Measured = Hosted::Stage::Budget::Median(&Row.Measured)
			.map(|Each| Each.to_string())
			.unwrap_or_else(|| String::from("-"));

		let Ratio = Row
			.Evaluation
			.Ratio_Basis_Points
			.map(|Each| format!("{Each}bp"))
			.unwrap_or_else(|| String::from("-bp"));

		println!(
			"  [{}] {} ({}, {}): baseline={} measured={} ratio={} tolerance={}bp samples={}/{}",
			Row.Evaluation.Verdict.As_Str(),
			Row.Benchmark,
			Row.Dimension,
			Row.Unit,
			Baseline,
			Measured,
			Ratio,
			Row.Evaluation.Tolerance_Basis_Points,
			Row.Evaluation.Baseline_Samples,
			Row.Evaluation.Measured_Samples,
		);
	}
}

use ::Generator::Runtime::Error::{Enum, Result::Type};

use ::Runtime::Root;
