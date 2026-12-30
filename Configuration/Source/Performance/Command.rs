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
//!     trace path), evaluates against the stored baseline, stores the report in
//!     the existing stage-cache manager (`performance/report`), optionally
//!     exports human-readable JSON to `--Output`, and with `--Check` fails on
//!     meaningful regressions.
//!   - `--AcceptBaseline`: stores the measured samples as the accepted
//!     `performance/baseline` report (or accepts the existing stored report's
//!     measured samples when `--Sample` is omitted).
//!   - `--Baseline <path>`: reads a human-readable baseline report export
//!     instead of the stored `performance/baseline` entry.
//!   - `--Output <path>`: also writes a human-readable report JSON export; the
//!     gate never reads it.
//!   - `--Check` without `--Sample`: re-evaluates the stored report against the
//!     accepted baseline; a missing default report is not a failure.
//!   - `--DryRun`: evaluates and prints without writing; `--JSON` prints the
//!     machine-readable catalog or report.
//! - `MUST` use `Hosted::Stage::Budget::Report` for every report write/read,
//!   `Performance::Store` for storage and `Hosted::Stage::Budget::Policy` for
//!   every comparison; no absolute host-specific thresholds and no build/launch
//!   orchestration.
//!
//! ## Limits
//!
//! - Produces no traces: existing build/scenario/log/size owners produce them
//!   in the authorized verification phase (commands in
//!   `Performance::Contract`).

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

	let mut Values:std::collections::BTreeMap<String, Vec<u64>> =
		std::collections::BTreeMap::new();

	let mut Sources:std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	for Entry in &Sample {
		let (ID, Path_Text) = match Entry.split_once('=') {
			Some((Left, Right)) => (Left.trim(), Some(Right.trim())),

			None => (Entry.trim(), None),
		};

		let Row = super::Catalog::Find(ID).ok_or_else(|| {
			Enum::Refused(format!(
				"unknown benchmark `{ID}`; run Performance --Plan"
			))
		})?;

		let Path = match Row.Source {
			super::Model::Source::Size_Report => None,

			_ => {
				let Some(Text) = Path_Text else {
					return Err(Enum::Refused(format!(
						"--Sample {ID}=<path> needs a trace path"
					)));
				};

				if Text.is_empty() {
					return Err(Enum::Refused(format!(
						"--Sample {ID}=<path> has an empty path"
					)));
				}

				Some(std::path::PathBuf::from(Text))
			},
		};

		let Extracted = super::Trace::Collect(&Root, Row, Path.as_deref())
			.map_err(Enum::Refused)?;

		Values.entry(Row.ID.to_string()).or_default().extend(Extracted);

		let Label = match &Path {
			Some(Each) => Each.display().to_string(),

			None => {
				format!("Ownership::Size::Collect::Report({})", Root.display())
			},
		};

		Sources.entry(Row.ID.to_string()).or_default().push(Label);
	}

	let Baseline_Report = if let Some(Path) = &Baseline {
		if !Path.exists() {
			return Err(Enum::Refused(format!(
				"baseline report {} does not exist",
				Path.display()
			)));
		}

		Some(Hosted::Stage::Budget::Report::Read(Path).map_err(Enum::Refused)?)
	} else {
		super::Store::Read(&Root, super::Contract::Baseline_Name)
			.map_err(Enum::Refused)?
	};

	if AcceptBaseline {
		let Measured = if !Values.is_empty() {
			super::Evaluate::Build_Samples(Rows, &Values, &Sources)
		} else if let Some(Existing) =
			super::Store::Read(&Root, super::Contract::Report_Name)
				.map_err(Enum::Refused)?
		{
			Existing.Measured
		} else if let Some(Path) = &Output {
			if Path.exists() {
				Hosted::Stage::Budget::Report::Read(Path)
					.map_err(Enum::Refused)?
					.Measured
			} else {
				return Err(Enum::Refused(String::from(
					"Performance --AcceptBaseline needs --Sample ... or an existing recorded report",
				)));
			}
		} else {
			return Err(Enum::Refused(String::from(
				"Performance --AcceptBaseline needs --Sample ... or an existing recorded report",
			)));
		};

		let Baseline_Values = super::Evaluate::Sample_Map(&Measured);

		let Evaluations = super::Evaluate::Evaluate_Rows(
			Rows,
			&Baseline_Values,
			&Baseline_Values,
		);

		let Report = Hosted::Stage::Budget::Report::New(
			Measured.clone(),
			Measured,
			Evaluations,
		);

		if !DryRun {
			super::Store::Write(&Root, super::Contract::Baseline_Name, &Report)
				.map_err(Enum::Refused)?;

			if let Some(Path) = &Output {
				Report.Write(Path).map_err(Enum::Refused)?;
			}
		}

		Print_Report(
			&Report,
			JSON,
			&format!("performance/{}", super::Contract::Baseline_Name),
			DryRun,
		);

		return Ok(());
	}

	if !Values.is_empty() {
		let Measured = super::Evaluate::Build_Samples(Rows, &Values, &Sources);

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_default();

		let Report =
			super::Evaluate::Build_Report(Rows, Baseline_Samples, Measured);

		if !DryRun {
			super::Store::Write(&Root, super::Contract::Report_Name, &Report)
				.map_err(Enum::Refused)?;

			if let Some(Path) = &Output {
				Report.Write(Path).map_err(Enum::Refused)?;
			}
		}

		Print_Report(
			&Report,
			JSON,
			&format!("performance/{}", super::Contract::Report_Name),
			DryRun,
		);

		if Check {
			super::Evaluate::Check(&Report).map_err(Enum::Refused)?;
		}

		return Ok(());
	}

	if Check {
		let Stored = super::Store::Read(&Root, super::Contract::Report_Name)
			.map_err(Enum::Refused)?;

		let Report = if let Some(Stored) = Stored {
			Some(Stored)
		} else if let Some(Path) = &Output {
			if Path.exists() {
				Some(
					Hosted::Stage::Budget::Report::Read(Path)
						.map_err(Enum::Refused)?,
				)
			} else {
				None
			}
		} else {
			None
		};

		let Some(Report) = Report else {
			if let Some(Path) = &Output {
				return Err(Enum::Refused(format!(
					"performance report {} does not exist",
					Path.display()
				)));
			}

			if JSON {
				println!(
					"{}",
					serde_json::json!({"Schema":super::Contract::Schema, "Status":"no-recorded-report"})
				);
			} else {
				println!(
					"performance: no recorded report in performance/{}; run Performance --Sample ... first",
					super::Contract::Report_Name
				);
			}

			return Ok(());
		};

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_else(|| Report.Baseline.clone());

		let Evaluated = super::Evaluate::Build_Report(
			Rows,
			Baseline_Samples,
			Report.Measured,
		);

		Print_Report(
			&Evaluated,
			JSON,
			&format!("performance/{}", super::Contract::Report_Name),
			DryRun,
		);

		super::Evaluate::Check(&Evaluated).map_err(Enum::Refused)?;

		return Ok(());
	}

	let Stored = super::Store::Read(&Root, super::Contract::Report_Name)
		.map_err(Enum::Refused)?;

	if let Some(Report) = Stored {
		Print_Report(
			&Report,
			JSON,
			&format!("performance/{}", super::Contract::Report_Name),
			DryRun,
		);
	} else if let Some(Path) = &Output {
		if Path.exists() {
			let Report = Hosted::Stage::Budget::Report::Read(Path)
				.map_err(Enum::Refused)?;

			Print_Report(&Report, JSON, &Path.display().to_string(), DryRun);
		} else {
			Print_Plan(JSON);
		}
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

	Location:&str,

	DryRun:bool,
) {
	if JSON {
		print!("{}", Report.Render_JSON());

		return;
	}

	println!(
		"performance report {} verdict={}{}",
		Location,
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
