//! # Performance::Command: the `Maintain Performance` verb
//!
//! ## Contract
//!
//! - `Fn(Sample, Baseline, Output, AcceptBaseline, Check, JSON, Plan, DryRun,
//!   Metrics, MetricsBaseline, MetricsOutput)`:
//!   - `--Plan`: prints the benchmark catalog and relative budgets; writes
//!     nothing.
//!   - `--Metrics`: builds the unified `Performance::Metrics` report from the
//!     stage-trace files named by `--Sample` rows whose source is
//!     `Stage_Trace`, stores it as `performance/metrics-report`, and prints it
//!     (`--JSON` prints the JSON report).
//!   - `--MetricsBaseline`: stores the metrics report built from the stage
//!     traces (or the existing stored `performance/metrics-report` when no
//!     stage trace is supplied) as `performance/metrics-baseline`.
//!   - `--MetricsOutput <path>`: exports the metrics report (or the stored one
//!     when no stage trace is supplied); a `.jsonl` path writes JSONL, any
//!     other path writes the pretty JSON report.
//!   - `--Check` also evaluates the stored metrics report against the stored
//!     metrics baseline through `Metrics::Check`.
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
//! - Trace-only `--Metrics` builds the sample from stage-trace files with no
//!   `Validate::Select` plan; `selection.*` and `selection.impact-*` budget
//!   rows stay `Incomparable` by design rather than fabricating closure counts.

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

	Metrics:bool,

	MetricsBaseline:bool,

	MetricsOutput:Option<std::path::PathBuf>,
) -> Type<()> {
	let Root = Root::Fn::Fn()?;

	let Rows = super::Catalog::Rows();

	if Plan {
		Print_Plan(JSON);

		return Ok(());
	}

	let mut Values:BBTreeMap<String, Vec<u64>> = BBTreeMap::new();

	let mut Sources:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Trace_Paths:Vec<std::path::PathBuf> = Vec::new();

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

		if Row.Source == super::Model::Source::Stage_Trace {
			if let Some(Each) = &Path {
				if !Trace_Paths.iter().any(|One| One == Each) {
					Trace_Paths.push(Each.clone());
				}
			}
		}
	}

	if Metrics || MetricsBaseline || MetricsOutput.is_some() {
		return Handle_Metrics(
			&Root,
			&Trace_Paths,
			Metrics,
			MetricsBaseline,
			MetricsOutput,
			Check,
			JSON,
			DryRun,
		)
		.map_err(Enum::Refused);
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

			super::Metrics::Check(&Root).map_err(Enum::Refused)?;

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

		super::Metrics::Check(&Root).map_err(Enum::Refused)?;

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

fn Handle_Metrics(
	Root:&std::path::Path,

	Trace_Paths:&[std::path::PathBuf],

	Metrics:bool,

	MetricsBaseline:bool,

	MetricsOutput:Option<std::path::PathBuf>,

	Check:bool,

	JSON:bool,

	DryRun:bool,
) -> Result<(), String> {
	let Report = if !Trace_Paths.is_empty() {
		let mut Sample = super::Metrics::Sample_From_Traces(Trace_Paths)?;

		Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

		let Report = super::Metrics::Build(&Sample);

		if !DryRun {
			if Metrics || MetricsBaseline {
				super::Metrics::Write_Report(Root, &Report)?;
			}

			if MetricsBaseline {
				super::Metrics::Write_Baseline(Root, &Report)?;
			}
		}

		Some(Report)
	} else if MetricsBaseline {
		let Some(Stored) = super::Metrics::Read_Report(Root)? else {
			return Err(String::from(
				"Performance --MetricsBaseline needs stage-trace --Sample <benchmark>=<path> paths or a stored metrics report",
			));
		};

		if !DryRun {
			super::Metrics::Write_Baseline(Root, &Stored)?;
		}

		Some(Stored)
	} else if MetricsOutput.is_some() {
		let Some(Stored) = super::Metrics::Read_Report(Root)? else {
			return Err(String::from(
				"Performance --MetricsOutput needs stage-trace --Sample <benchmark>=<path> paths or a stored metrics report",
			));
		};

		Some(Stored)
	} else if Metrics {
		return Err(String::from(
			"Performance --Metrics needs at least one stage-trace --Sample <benchmark>=<path>",
		));
	} else {
		None
	};

	if let Some(Report) = &Report {
		if let Some(Path) = MetricsOutput {
			let JSONL = Path
				.extension()
				.and_then(|Each| Each.to_str())
				.is_some_and(|Each| Each.eq_ignore_ascii_case("jsonl"));

			let Text = if JSONL {
				super::Metrics::Render_JSONL(Report)
			} else {
				super::Metrics::Render_JSON(Report)
			};

			if !DryRun {
				Hosted::File::WriteAtomic::Fn(&Path, &Text)?;

				let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);
			}
		}

		Print_Metrics(Report, JSON);
	}

	if Check {
		super::Metrics::Check(Root)?;
	}

	Ok(())
}

fn Print_Metrics(Report:&super::Metrics::Report, JSON:bool) {
	if JSON {
		print!("{}", super::Metrics::Render_JSON(Report));

		return;
	}

	println!(
		"performance metrics: stages={} owners={} runs={} failed={}",
		Report.Fanout.Stages,
		Report.Fanout.Owners,
		Report.Fanout.Runs,
		Report.Fanout.Failed,
	);

	for Stage in &Report.Stages {
		println!(
			"  {} [{}] runs={} hits={} repairs={} misses={} skips={} uncached={} failed={} wall={}ms rebuild={}ms",
			Stage.Stage,
			Stage.Owner,
			Stage.Runs,
			Stage.Hits,
			Stage.Repairs,
			Stage.Misses,
			Stage.Skips,
			Stage.Uncached,
			Stage.Failed,
			Stage.Wall_Millis,
			Stage.Rebuild_Wall_Millis,
		);
	}

	if let Some(Cache) = &Report.Cache {
		println!(
			"  cache: hits={} misses={} repairs={} skips={} evicted={} corrupt={} compaction_no_progress={} compaction_failed={}",
			Cache.Hits,
			Cache.Misses,
			Cache.Repairs,
			Cache.Skips,
			Cache.Evicted,
			Cache.Corrupt,
			Cache.Compaction_No_Progress,
			Cache.Compaction_Failed,
		);
	}

	if let Some(Fact) = &Report.Fact_Scan {
		println!(
			"  fact-scan: files={} cached={} parsed={} index_hits={} index_misses={} removed={} renamed={} garbage_collected={} bytes_read={}",
			Fact.Files,
			Fact.Cached,
			Fact.Parsed,
			Fact.Index_Hits,
			Fact.Index_Misses,
			Fact.Removed,
			Fact.Renamed,
			Fact.Garbage_Collected,
			Fact.Bytes_Read,
		);
	}

	if let Some(Side_Pass) = &Report.Side_Pass {
		println!(
			"  side-pass-cache: hits={} misses={} derived={} published={} pruned={}",
			Side_Pass.Hits,
			Side_Pass.Misses,
			Side_Pass.Derived,
			Side_Pass.Published,
			Side_Pass.Pruned,
		);
	}

	if let Some(Scan) = &Report.Scan {
		println!(
			"  scan-cache: file_hits={} file_misses={} text_hits={} text_misses={} parsed_hits={} parsed_misses={} parsed_errors={} directory_hits={} directory_misses={} directory_errors={}",
			Scan.File_Hits,
			Scan.File_Misses,
			Scan.Text_Hits,
			Scan.Text_Misses,
			Scan.Parsed_Hits,
			Scan.Parsed_Misses,
			Scan.Parsed_Errors,
			Scan.Directory_Hits,
			Scan.Directory_Misses,
			Scan.Directory_Errors,
		);
	}

	if let Some(Selection) = &Report.Selection {
		println!(
			"  selection: mode={} selected={} outcome_runs={} outcome_hits={} outcome_executed={}",
			Selection.Selection.Mode,
			Selection.Selection.Selected_Total,
			Selection.Outcome_Runs,
			Selection.Outcome_Hits,
			Selection.Outcome_Executed,
		);

		if let Some(Impact) = &Selection.Selection.Impact {
			println!(
				"  selection-impact: mode={} full_fallback={} owners={} fact_families={} producers={} artifacts={} stages={} shards={} cross_owner={} cross_shard={} reasons={} total={}",
				Impact.Mode,
				Impact.Full_Fallback,
				Impact.Owners,
				Impact.Fact_Families,
				Impact.Producers,
				Impact.Artifacts,
				Impact.Stages,
				Impact.Shards,
				Impact.Cross_Owner,
				Impact.Cross_Shard,
				Impact.Reasons,
				Impact.Total,
			);
		}
	}

	if let Some(Verification) = &Report.Verification {
		println!(
			"  verification: test_runs={} test_hits={} test_misses={} test_uncached={} test_failed={} test_wall={}ms test_rebuild={}ms shard_runs={} shard_failed={} scenario_runs={} scenario_hits={} scenario_misses={} scenario_uncached={} scenario_failed={} scenario_wall={}ms parallel_lanes={} outcomes={} validate={} gate={} test={} scenario={} other={}",
			Verification.Test_Runs,
			Verification.Test_Hits,
			Verification.Test_Misses,
			Verification.Test_Uncached,
			Verification.Test_Failed,
			Verification.Test_Wall_Millis,
			Verification.Test_Rebuild_Wall_Millis,
			Verification.Shard_Runs,
			Verification.Shard_Failed,
			Verification.Scenario_Runs,
			Verification.Scenario_Hits,
			Verification.Scenario_Misses,
			Verification.Scenario_Uncached,
			Verification.Scenario_Failed,
			Verification.Scenario_Wall_Millis,
			Verification.Parallel_Lanes,
			Verification.Outcomes_Total,
			Verification.Outcomes_Validate,
			Verification.Outcomes_Gate,
			Verification.Outcomes_Test,
			Verification.Outcomes_Scenario,
			Verification.Outcomes_Other,
		);

		if let Some(Test) = &Verification.Test {
			println!(
				"  test: mode={} full={} release={} selected={} executed={} passed={} cached={} failed={} rust={} vitest={} typescript={} negative_controls={}",
				Test.Mode,
				Test.Full,
				Test.Release,
				Test.Selected_Suites,
				Test.Executed,
				Test.Passed,
				Test.Cached,
				Test.Failed,
				Test.Rust_Suites,
				Test.Vitest_Suites,
				Test.TypeScript_Suites,
				Test.Negative_Controls,
			);
		}
	}

	if let Some(Prune) = &Report.Verification_Prune {
		println!(
			"  verification-prune: scanned={} kept={} pruned={} corrupt={} failed={} reclaimed_bytes={} invalidated={} namespaces={}",
			Prune.Scanned,
			Prune.Kept,
			Prune.Pruned,
			Prune.Corrupt,
			Prune.Failed,
			Prune.Reclaimed_Bytes,
			Prune.Invalidated,
			Prune.Namespaces.len(),
		);
	}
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

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Root;
