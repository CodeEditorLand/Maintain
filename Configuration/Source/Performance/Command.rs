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
//!     (`--JSON` prints the JSON report). Text output includes the
//!     `shard-provenance` roots and per-shard run/hit/miss/recomputed/failed
//!     totals plus the `certificate-cache` collector and `certificate-outcomes`
//!     rows whenever the verification report carries them, plus the
//!     `verification-prune` and `package-prune` snapshots when present.
//!     Trace-only `--Metrics --Sample stage-trace=...` reports attach the
//!     current per-shard roots from `Provenance::Shard::Snapshot(Root)`, the
//!     process-local certificate collector snapshot and the shared ledger
//!     outcomes (real telemetry, never fabricated counts). When the `Pipeline`
//!     row carries `Impact`/`Verification_Prune` context, additive
//!     `pipeline-impact` / `pipeline-verification-prune` /
//!     `pipeline-shard-provenance` / `pipeline-certificate-outcomes` lines are
//!     appended through `Pipeline_Row_Text`, after `Pipeline_Row_Detail_Text`
//!     summary/savings/per-stage lines; additive `cache-layout`,
//!     `documentation`, `package` and `execution` lines project rows that are
//!     otherwise JSON/JSONL-only, and additive detail lines (`cache-detail`,
//!     `cache-shard`, `selection-detail`, `verification-detail`, `test-why`,
//!     `outcome-stage`, `shard-root`, `shard-provenance-idle`,
//!     `certificate-outcome`, `certificate-row`, `fact-scan-detail`,
//!     `scan-cache-detail`, `documentation-why`, `package-why`,
//!     `pipeline-savings`, `stage-detail`, `stage-why`, `test-detail`) and
//!     prune-namespace/pipeline shard-certificate detail lines project
//!     remaining row sub-fields; an additive `schema: <tag>` line exposes the
//!     report schema tag (JSONL rows remain kind-self-describing, so no
//!     `schema` JSONL kind is added and trace-only stays fanout-only); text
//!     without those rows is unchanged.
//!   - `--MetricsBaseline`: stores the metrics report built from the stage
//!     traces (or the existing stored `performance/metrics-report` when no
//!     stage trace is supplied) as `performance/metrics-baseline`.
//!   - `--MetricsOutput <path>`: exports the metrics report (or the stored one
//!     when no stage trace is supplied); a `.jsonl` path writes JSONL, any
//!     other path writes the pretty JSON report.
//!   - `--Check` also evaluates the stored metrics report against the stored
//!     metrics baseline through `Metrics::Check::Fn`.
//!   - Budget verdict export: `Performance::Metrics::Budget::Evaluate_JSON::Fn`
//!     / `Evaluate_JSONL::Fn` provide additive deterministic verdict
//!     projections (`Land.PerformanceBudgetVerdicts/1`, rows in
//!     `Budget::Rows::Fn` order); `--Check` and `--Metrics --JSON` keep their
//!     existing text/JSON output and exit behavior unchanged.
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
//!   `PerformanceCore::Store` for storage and `Hosted::Stage::Budget::Policy`
//!   for every comparison; no absolute host-specific thresholds and no
//!   build/launch orchestration.
//!
//! ## Limits
//!
//! - Produces no traces: existing build/scenario/log/size owners produce them
//!   in the authorized verification phase (commands in
//!   `PerformanceCore::Contract`).
//! - Trace-only `--Metrics` builds the sample from stage-trace files with no
//!   `Validate::Select` plan; `selection.*` and `selection.impact-*` budget
//!   rows stay `Incomparable` by design rather than fabricating closure counts.

/// Run the `Maintain Performance` verb.
pub fn Fn(
	Sample: Vec<String>,

	Baseline: Option<std::path::PathBuf>,

	Output: Option<std::path::PathBuf>,

	AcceptBaseline: bool,

	Check: bool,

	JSON: bool,

	Plan: bool,

	DryRun: bool,

	Metrics: bool,

	MetricsBaseline: bool,

	MetricsOutput: Option<std::path::PathBuf>,
) -> ErrorResultType<()> {
	let Root = Root::Fn::Fn()?;

	let Rows = ::PerformanceCore::Catalog::Rows();

	if Plan {
		Print_Plan(JSON);

		return Ok(());
	}

	let mut Values: BBTreeMap<String, Vec<u64>> = BBTreeMap::new();

	let mut Sources: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Trace_Paths: Vec<std::path::PathBuf> = Vec::new();

	for Entry in &Sample {
		let (ID, Path_Text) = match Entry.split_once('=') {
			Some((Left, Right)) => (Left.trim(), Some(Right.trim())),

			None => (Entry.trim(), None),
		};

		let Row = ::PerformanceCore::Catalog::Find(ID).ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"unknown benchmark `{ID}`; run Performance --Plan"
			))
		})?;

		let Path = match Row.Source {
			::PerformanceCore::Model::Source::Size_Report => None,

			_ => {
				let Some(Text) = Path_Text else {
					return Err(RuntimeErrorEnum::Refused(format!(
						"--Sample {ID}=<path> needs a trace path"
					)));
				};

				if Text.is_empty() {
					return Err(RuntimeErrorEnum::Refused(format!(
						"--Sample {ID}=<path> has an empty path"
					)));
				}

				Some(std::path::PathBuf::from(Text))
			},
		};

		let Extracted = super::Trace::Collect(&Root, Row, Path.as_deref())
			.map_err(RuntimeErrorEnum::Refused)?;

		Values.entry(Row.ID.to_string()).or_default().extend(Extracted);

		let Label = match &Path {
			Some(Each) => Each.display().to_string(),

			None => {
				format!("Ownership::Size::Collect::Report({})", Root.display())
			},
		};

		Sources.entry(Row.ID.to_string()).or_default().push(Label);

		if Row.Source == ::PerformanceCore::Model::Source::Stage_Trace {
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
		.map_err(RuntimeErrorEnum::Refused);
	}

	let Baseline_Report = if let Some(Path) = &Baseline {
		if !Path.exists() {
			return Err(RuntimeErrorEnum::Refused(format!(
				"baseline report {} does not exist",
				Path.display()
			)));
		}

		Some(
			Hosted::Stage::Budget::Report::Read(Path)
				.map_err(RuntimeErrorEnum::Refused)?,
		)
	} else {
		::PerformanceCore::Store::Read(
			&Root,
			::PerformanceCore::Contract::Baseline_Name,
		)
		.map_err(RuntimeErrorEnum::Refused)?
	};

	if AcceptBaseline {
		let Measured = if !Values.is_empty() {
			::PerformanceCore::Evaluate::Build_Samples(Rows, &Values, &Sources)
		} else if let Some(Existing) = ::PerformanceCore::Store::Read(
			&Root,
			::PerformanceCore::Contract::Report_Name,
		)
		.map_err(RuntimeErrorEnum::Refused)?
		{
			Existing.Measured
		} else if let Some(Path) = &Output {
			if Path.exists() {
				Hosted::Stage::Budget::Report::Read(Path)
					.map_err(RuntimeErrorEnum::Refused)?
					.Measured
			} else {
				return Err(RuntimeErrorEnum::Refused(String::from(
					"Performance --AcceptBaseline needs --Sample ... or an existing recorded report",
				)));
			}
		} else {
			return Err(RuntimeErrorEnum::Refused(String::from(
				"Performance --AcceptBaseline needs --Sample ... or an existing recorded report",
			)));
		};

		let Baseline_Values =
			::PerformanceCore::Evaluate::Sample_Map(&Measured);

		let Evaluations = ::PerformanceCore::Evaluate::Evaluate_Rows(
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
			::PerformanceCore::Store::Write(
				&Root,
				::PerformanceCore::Contract::Baseline_Name,
				&Report,
			)
			.map_err(RuntimeErrorEnum::Refused)?;

			if let Some(Path) = &Output {
				Report.Write(Path).map_err(RuntimeErrorEnum::Refused)?;
			}
		}

		Print_Report(
			&Report,
			JSON,
			&format!(
				"performance/{}",
				::PerformanceCore::Contract::Baseline_Name
			),
			DryRun,
		);

		return Ok(());
	}

	if !Values.is_empty() {
		let Measured =
			::PerformanceCore::Evaluate::Build_Samples(Rows, &Values, &Sources);

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_default();

		let Report = ::PerformanceCore::Evaluate::Build_Report(
			Rows,
			Baseline_Samples,
			Measured,
		);

		if !DryRun {
			::PerformanceCore::Store::Write(
				&Root,
				::PerformanceCore::Contract::Report_Name,
				&Report,
			)
			.map_err(RuntimeErrorEnum::Refused)?;

			if let Some(Path) = &Output {
				Report.Write(Path).map_err(RuntimeErrorEnum::Refused)?;
			}
		}

		Print_Report(
			&Report,
			JSON,
			&format!(
				"performance/{}",
				::PerformanceCore::Contract::Report_Name
			),
			DryRun,
		);

		if Check {
			::PerformanceCore::Evaluate::Check(&Report)
				.map_err(RuntimeErrorEnum::Refused)?;
		}

		return Ok(());
	}

	if Check {
		let Stored = ::PerformanceCore::Store::Read(
			&Root,
			::PerformanceCore::Contract::Report_Name,
		)
		.map_err(RuntimeErrorEnum::Refused)?;

		let Report = if let Some(Stored) = Stored {
			Some(Stored)
		} else if let Some(Path) = &Output {
			if Path.exists() {
				Some(
					Hosted::Stage::Budget::Report::Read(Path)
						.map_err(RuntimeErrorEnum::Refused)?,
				)
			} else {
				None
			}
		} else {
			None
		};

		let Some(Report) = Report else {
			if let Some(Path) = &Output {
				return Err(RuntimeErrorEnum::Refused(format!(
					"performance report {} does not exist",
					Path.display()
				)));
			}

			super::Metrics::Check::Fn(&Root)
				.map_err(RuntimeErrorEnum::Refused)?;

			if JSON {
				println!(
					"{}",
					serde_json::json!({"Schema": ::PerformanceCore::Contract::Schema, "Status":"no-recorded-report"})
				);
			} else {
				println!(
					"performance: no recorded report in performance/{}; run Performance --Sample ... first",
					::PerformanceCore::Contract::Report_Name
				);
			}

			return Ok(());
		};

		let Baseline_Samples = Baseline_Report
			.as_ref()
			.map(|Each| Each.Measured.clone())
			.unwrap_or_else(|| Report.Baseline.clone());

		let Evaluated = ::PerformanceCore::Evaluate::Build_Report(
			Rows,
			Baseline_Samples,
			Report.Measured,
		);

		Print_Report(
			&Evaluated,
			JSON,
			&format!(
				"performance/{}",
				::PerformanceCore::Contract::Report_Name
			),
			DryRun,
		);

		::PerformanceCore::Evaluate::Check(&Evaluated)
			.map_err(RuntimeErrorEnum::Refused)?;

		super::Metrics::Check::Fn(&Root).map_err(RuntimeErrorEnum::Refused)?;

		return Ok(());
	}

	let Stored = ::PerformanceCore::Store::Read(
		&Root,
		::PerformanceCore::Contract::Report_Name,
	)
	.map_err(RuntimeErrorEnum::Refused)?;

	if let Some(Report) = Stored {
		Print_Report(
			&Report,
			JSON,
			&format!(
				"performance/{}",
				::PerformanceCore::Contract::Report_Name
			),
			DryRun,
		);
	} else if let Some(Path) = &Output {
		if Path.exists() {
			let Report = Hosted::Stage::Budget::Report::Read(Path)
				.map_err(RuntimeErrorEnum::Refused)?;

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
	Root: &std::path::Path,

	Trace_Paths: &[std::path::PathBuf],

	Metrics: bool,

	MetricsBaseline: bool,

	MetricsOutput: Option<std::path::PathBuf>,

	Check: bool,

	JSON: bool,

	DryRun: bool,
) -> Result<(), String> {
	let Report = if !Trace_Paths.is_empty() {
		let mut Sample =
			super::Metrics::Sample::Traces::From_Traces(Trace_Paths)?;

		if let Ok((Roots, Root_All)) = crate::Provenance::Shard::Snapshot(Root)
		{
			Sample.Shard_Roots = Roots;

			Sample.Shard_Root_All = Root_All;
		}

		Sample.Certificate = super::Metrics::Certificate::Snapshot();

		Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

		let Report = super::Metrics::Build::Fn(&Sample);

		if !DryRun {
			if Metrics || MetricsBaseline {
				super::Metrics::Store::Report::Write(Root, &Report)?;
			}

			if MetricsBaseline {
				super::Metrics::Store::Baseline::Write(Root, &Report)?;
			}
		}

		Some(Report)
	} else if MetricsBaseline {
		let Some(Stored) = super::Metrics::Store::Report::Read(Root)? else {
			return Err(String::from(
				"Performance --MetricsBaseline needs stage-trace --Sample <benchmark>=<path> paths or a stored metrics report",
			));
		};

		if !DryRun {
			super::Metrics::Store::Baseline::Write(Root, &Stored)?;
		}

		Some(Stored)
	} else if MetricsOutput.is_some() {
		let Some(Stored) = super::Metrics::Store::Report::Read(Root)? else {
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
				super::Metrics::Render::JSONL::Fn(Report)
			} else {
				super::Metrics::Render::JSON::Fn(Report)
			};

			if !DryRun {
				Hosted::File::WriteAtomic::Fn(&Path, &Text)?;

				let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);
			}
		}

		Print_Metrics(Report, JSON);
	}

	if Check {
		super::Metrics::Check::Fn(Root)?;
	}

	Ok(())
}

fn Print_Metrics(Report: &super::Metrics::Report::Row::Struct, JSON: bool) {
	if JSON {
		print!("{}", super::Metrics::Render::JSON::Fn(Report));

		return;
	}

	print!("{}", Report_Text(Report));
}

/// Deterministic full text report (`Print_Metrics` non-JSON output): header,
/// schema line, stage/cache/fact/scan/documentation/selection/verification/
/// prune/package/execution/pipeline rows and their additive detail lines in
/// fixed order.
pub fn Report_Text(Report: &super::Metrics::Report::Row::Struct) -> String {
	let mut Out = String::new();

	fn Push(Out: &mut String, Line: &str) {
		Out.push_str(Line);

		Out.push('\n');
	}

	Push(
		&mut Out,
		&format!(
			"performance metrics: stages={} owners={} runs={} failed={}",
			Report.Fanout.Stages,
			Report.Fanout.Owners,
			Report.Fanout.Runs,
			Report.Fanout.Failed,
		),
	);

	Push(&mut Out, &Schema_Text(Report));

	for Stage in &Report.Stages {
		Push(
			&mut Out,
			&format!(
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
			),
		);

		for Line in Stage_Row_Detail_Text(Stage) {
			Push(&mut Out, &Line);
		}
	}

	if let Some(Cache) = &Report.Cache {
		Push(
			&mut Out,
			&format!(
				"  cache: hits={} misses={} repairs={} skips={} evicted={} corrupt={} compaction_no_progress={} compaction_failed={}",
				Cache.Hits,
				Cache.Misses,
				Cache.Repairs,
				Cache.Skips,
				Cache.Evicted,
				Cache.Corrupt,
				Cache.Compaction_No_Progress,
				Cache.Compaction_Failed,
			),
		);

		for Line in Cache_Row_Detail_Text(Cache) {
			Push(&mut Out, &Line);
		}
	}

	for Layout in &Report.Cache_Layout {
		Push(&mut Out, &Cache_Layout_Row_Text(Layout));
	}

	if let Some(Fact) = &Report.Fact_Scan {
		Push(
			&mut Out,
			&format!(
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
			),
		);

		Push(&mut Out, &Fact_Row_Detail_Text(Fact));
	}

	if let Some(Side_Pass) = &Report.Side_Pass {
		Push(
			&mut Out,
			&format!(
				"  side-pass-cache: hits={} misses={} derived={} published={} pruned={}",
				Side_Pass.Hits,
				Side_Pass.Misses,
				Side_Pass.Derived,
				Side_Pass.Published,
				Side_Pass.Pruned,
			),
		);
	}

	if let Some(Scan) = &Report.Scan {
		Push(
			&mut Out,
			&format!(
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
			),
		);

		Push(&mut Out, &Scan_Row_Detail_Text(Scan));
	}

	if let Some(Documentation) = &Report.Documentation {
		Push(&mut Out, &Documentation_Row_Text(Documentation));

		for Line in Documentation_Row_Why_Text(Documentation) {
			Push(&mut Out, &Line);
		}
	}

	if let Some(Selection) = &Report.Selection {
		Push(
			&mut Out,
			&format!(
				"  selection: mode={} selected={} outcome_runs={} outcome_hits={} outcome_executed={}",
				Selection.Selection.Mode,
				Selection.Selection.Selected_Total,
				Selection.Outcome_Runs,
				Selection.Outcome_Hits,
				Selection.Outcome_Executed,
			),
		);

		if let Some(Impact) = &Selection.Selection.Impact {
			Push(
				&mut Out,
				&format!(
					"  selection-impact: mode={} full_fallback={} owners={} fact_families={} producers={} artifacts={} stages={} shards={} cross_owner={} cross_shard={} reasons={} total={}",
					Impact.Mode,
					Impact.Full_Fallback,
					Impact.Owners.Value(),
					Impact.Fact_Families.Value(),
					Impact.Producers.Value(),
					Impact.Artifacts.Value(),
					Impact.Stages.Value(),
					Impact.Shards.Value(),
					Impact.Cross_Owner.Value(),
					Impact.Cross_Shard.Value(),
					Impact.Reasons.Value(),
					Impact.Total.Value(),
				),
			);
		}

		Push(&mut Out, &Selection_Row_Detail_Text(Selection));
	}

	if let Some(Verification) = &Report.Verification {
		Push(
			&mut Out,
			&format!(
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
			),
		);

		if let Some(Test) = &Verification.Test {
			Push(
				&mut Out,
				&format!(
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
				),
			);

			Push(&mut Out, &Test_Selection_Detail_Text(Test));
		}

		if !Verification.Shard_Roots.is_empty()
			|| !Verification.Shard_Provenance.is_empty()
		{
			Push(
				&mut Out,
				&format!(
					"  shard-provenance: roots={} root_all={} rows={} runs={} hits={} misses={} recomputed={} failed={} wall={}ms",
					Verification.Shard_Roots.len(),
					Verification.Shard_Root_All,
					Verification.Shard_Provenance.len(),
					Verification.Shard_Provenance_Runs,
					Verification.Shard_Provenance_Hits,
					Verification.Shard_Provenance_Misses,
					Verification.Shard_Provenance_Recomputed,
					Verification.Shard_Provenance_Failed,
					Verification.Shard_Provenance_Wall_Millis,
				),
			);

			for Shard in &Verification.Shard_Provenance {
				if Shard.Runs == 0 {
					continue;
				}

				Push(
					&mut Out,
					&format!(
						"    shard {} root={} runs={} hits={} misses={} uncached={} recomputed={} failed={} wall={}ms",
						Shard.Shard,
						Shard.Root,
						Shard.Runs,
						Shard.Hits,
						Shard.Misses,
						Shard.Uncached,
						Shard.Recomputed,
						Shard.Failed,
						Shard.Wall_Millis,
					),
				);
			}
		}

		if let Some(Certificate) = &Verification.Certificate {
			Push(
				&mut Out,
				&format!(
					"  certificate-cache: hits={} misses={} rechecks={} recorded={} certificates={}",
					Certificate.Hits,
					Certificate.Misses,
					Certificate.Rechecks,
					Certificate.Recorded,
					Certificate.Certificates.len(),
				),
			);
		}

		if !Verification.Certificate_Outcomes.is_empty() {
			Push(
				&mut Out,
				&format!(
					"  certificate-outcomes: rows={} hits={} misses={} passed={} failed={}",
					Verification.Certificate_Outcomes.len(),
					Verification.Certificate_Outcome_Hits,
					Verification.Certificate_Outcome_Misses,
					Verification.Certificate_Outcome_Passed,
					Verification.Certificate_Outcome_Failed,
				),
			);
		}

		for Line in Verification_Row_Detail_Text(Verification) {
			Push(&mut Out, &Line);
		}
	}

	if let Some(Prune) = &Report.Verification_Prune {
		Push(
			&mut Out,
			&format!(
				"  verification-prune: scanned={} kept={} pruned={} corrupt={} failed={} reclaimed_bytes={} invalidated={} namespaces={}",
				Prune.Scanned,
				Prune.Kept,
				Prune.Pruned,
				Prune.Corrupt,
				Prune.Failed,
				Prune.Reclaimed_Bytes,
				Prune.Invalidated,
				Prune.Namespaces.len(),
			),
		);

		for Line in Verification_Prune_Detail_Text(Prune) {
			Push(&mut Out, &Line);
		}
	}

	if let Some(Package) = &Report.Package {
		Push(&mut Out, &Package_Row_Text(Package));

		for Line in Package_Row_Why_Text(Package) {
			Push(&mut Out, &Line);
		}
	}

	if let Some(Prune) = &Report.Package_Prune {
		Push(
			&mut Out,
			&format!(
				"  package-prune: scanned={} kept={} pruned={} corrupt={} failed={} objects_removed={} reclaimed_bytes={} invalidated={}",
				Prune.Scanned,
				Prune.Kept,
				Prune.Pruned,
				Prune.Corrupt,
				Prune.Failed,
				Prune.Objects_Removed,
				Prune.Reclaimed_Bytes,
				Prune.Invalidated,
			),
		);
	}

	if let Some(Execution) = &Report.Execution {
		Push(&mut Out, &Execution_Row_Text(Execution));
	}

	if let Some(Pipeline) = &Report.Pipeline {
		for Line in Pipeline_Row_Detail_Text(Pipeline) {
			Push(&mut Out, &Line);
		}

		for Line in Pipeline_Row_Text(Pipeline) {
			Push(&mut Out, &Line);
		}
	}

	Out
}

/// Additive deterministic text lines for a `Pipeline::Row::Struct`'s carried
/// Impact closure, verification-prune and shard-provenance/certificate-outcome
/// context; empty when the row carries none so existing `Print_Metrics` text
/// is unchanged.
pub fn Pipeline_Row_Text(
	Row: &super::Metrics::Pipeline::Row::Struct,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	if let Some(Impact) = &Row.Impact {
		Lines.push(format!(
			"  pipeline-impact: mode={} full_fallback={} owners={} fact_families={} producers={} artifacts={} stages={} shards={} cross_owner={} cross_shard={} reasons={} total={}",

			Impact.Mode,

			Impact.Full_Fallback,

			Impact.Owners.Value(),

			Impact.Fact_Families.Value(),

			Impact.Producers.Value(),

			Impact.Artifacts.Value(),

			Impact.Stages.Value(),

			Impact.Shards.Value(),

			Impact.Cross_Owner.Value(),

			Impact.Cross_Shard.Value(),

			Impact.Reasons.Value(),

			Impact.Total.Value(),
		));
	}

	if let Some(Prune) = &Row.Verification_Prune {
		Lines.push(format!(
			"  pipeline-verification-prune: scanned={} kept={} pruned={} corrupt={} failed={} reclaimed_bytes={} invalidated={} namespaces={}",

			Prune.Scanned,

			Prune.Kept,

			Prune.Pruned,

			Prune.Corrupt,

			Prune.Failed,

			Prune.Reclaimed_Bytes,

			Prune.Invalidated,

			Prune.Namespaces.len(),
		));
	}

	if let Some(Shard) = &Row.Shard_Provenance {
		Lines.push(format!(
			"  pipeline-shard-provenance: roots={} shard_outcomes={} certificate_outcomes={} certificate_cache={}",

			Shard["shards"].as_array().map(Vec::len).unwrap_or(0),

			Shard["shard_outcomes"].as_array().map(Vec::len).unwrap_or(0),

			Shard["certificate_outcomes"].as_array().map(Vec::len).unwrap_or(0),

			Shard["certificate_cache"].is_null() == false,
		));
	}

	if let Some(Certificate) = &Row.Certificate_Outcomes {
		Lines.push(format!(
			"  pipeline-certificate-outcomes: rows={} collector={}",
			Certificate["outcomes"].as_array().map(Vec::len).unwrap_or(0),
			Certificate["collector"].is_null() == false,
		));
	}

	Lines
}

/// Additive deterministic text line for one shared cache-layout family row.
pub fn Cache_Layout_Row_Text(
	Row: &super::Metrics::Cache::Layout::Struct,
) -> String {
	format!(
		"  cache-layout: kind={} namespace={} limits_prefix={} present={} entries={} entry_bytes={} objects={} object_bytes={} trees={} tree_bytes={} leases={} lease_bytes={} other={} other_bytes={} total_files={} total_bytes={} collects={} updated={} last_evicted={} last_expired={} last_corrupt_removed={} last_temps_removed={} last_objects_removed={}",
		Row.Kind,
		Row.Namespace.as_deref().unwrap_or("-"),
		Row.Limits_Prefix.as_deref().unwrap_or("-"),
		Row.Present,
		Row.Entries,
		Row.Entry_Bytes,
		Row.Objects,
		Row.Object_Bytes,
		Row.Trees,
		Row.Tree_Bytes,
		Row.Leases,
		Row.Lease_Bytes,
		Row.Other,
		Row.Other_Bytes,
		Row.Total_Files,
		Row.Total_Bytes,
		Row.Collects,
		Row.Updated,
		Row.Last_Evicted,
		Row.Last_Expired,
		Row.Last_Corrupt_Removed,
		Row.Last_Temps_Removed,
		Row.Last_Objects_Removed,
	)
}

/// Additive deterministic text line for the documentation cache row.
pub fn Documentation_Row_Text(Row: &::PerformanceDocumentation::Row) -> String {
	format!(
		"  documentation: template_index_hits={} template_index_misses={} template_card_hits={} template_card_misses={} manual_tree_hits={} manual_tree_misses={} manual_page_hits={} manual_page_misses={} manual_icon_hits={} manual_icon_misses={} coverage_matrix_fix_hits={} coverage_matrix_fix_misses={} documentation_hits={} documentation_misses={} documentation_repairs={} documentation_uncached={} documentation_changed={} documentation_failures={} publish_hits={} publish_misses={} publish_repairs={} publish_verified={} publish_failures={} documentation_gc_runs={} documentation_gc_pruned={} publish_gc_pruned={} reused_pages={} rendered_pages={} reused_cards={} rendered_cards={} reused_icons={} rendered_icons={} uncached={} changed={}",
		Row.Template_Index_Hits,
		Row.Template_Index_Misses,
		Row.Template_Card_Hits,
		Row.Template_Card_Misses,
		Row.Manual_Tree_Hits,
		Row.Manual_Tree_Misses,
		Row.Manual_Page_Hits,
		Row.Manual_Page_Misses,
		Row.Manual_Icon_Hits,
		Row.Manual_Icon_Misses,
		Row.Coverage_Matrix_Fix_Hits,
		Row.Coverage_Matrix_Fix_Misses,
		Row.Documentation_Hits,
		Row.Documentation_Misses,
		Row.Documentation_Repairs,
		Row.Documentation_Uncached,
		Row.Documentation_Changed,
		Row.Documentation_Failures,
		Row.Publish_Hits,
		Row.Publish_Misses,
		Row.Publish_Repairs,
		Row.Publish_Verified,
		Row.Publish_Failures,
		Row.Documentation_Gc_Runs,
		Row.Documentation_Gc_Pruned,
		Row.Publish_Gc_Pruned,
		Row.Reused_Pages,
		Row.Rendered_Pages,
		Row.Reused_Cards,
		Row.Rendered_Cards,
		Row.Reused_Icons,
		Row.Rendered_Icons,
		Row.Uncached,
		Row.Changed,
	)
}

/// Additive deterministic text line for the package copy/stage metrics row.
pub fn Package_Row_Text(Row: &super::Metrics::Package::Row) -> String {
	format!(
		"  package: copy_hits={} copy_repairs={} copy_misses={} copy_skips={} copy_uncached={} stage_hits={} stage_repairs={} stage_misses={} stage_skips={} stage_uncached={} reused={} copied={} removed={} reused_bytes={} copied_bytes={} copy_wall={}ms copy_wall_max={}ms stage_wall={}ms stage_wall_max={}ms copy_changed={} stage_changed={}",
		Row.Copy_Hits,
		Row.Copy_Repairs,
		Row.Copy_Misses,
		Row.Copy_Skips,
		Row.Copy_Uncached,
		Row.Stage_Hits,
		Row.Stage_Repairs,
		Row.Stage_Misses,
		Row.Stage_Skips,
		Row.Stage_Uncached,
		Row.Reused,
		Row.Copied,
		Row.Removed,
		Row.Reused_Bytes,
		Row.Copied_Bytes,
		Row.Copy_Wall_Millis,
		Row.Copy_Wall_Millis_Max,
		Row.Stage_Wall_Millis,
		Row.Stage_Wall_Millis_Max,
		Row.Copy_Changed,
		Row.Stage_Changed,
	)
}

/// Additive deterministic text line for the execution lane row.
pub fn Execution_Row_Text(
	Row: &super::Metrics::Execution::Row::Struct,
) -> String {
	format!(
		"  execution: tracked={} direct={} interactive_capacity={} interactive_active={} interactive_waiting={} interactive_submitted={} interactive_completed={} interactive_panicked={} interactive_dropped={} interactive_rejected={} interactive_blocking={} normal_capacity={} normal_active={} normal_waiting={} normal_submitted={} normal_completed={} normal_panicked={} normal_dropped={} normal_rejected={} normal_blocking={} background_capacity={} background_active={} background_waiting={} background_submitted={} background_completed={} background_panicked={} background_dropped={} background_rejected={} background_blocking={}",
		Row.Tracked,
		Row.Direct,
		Row.Interactive.Capacity,
		Row.Interactive.Active,
		Row.Interactive.Waiting,
		Row.Interactive.Submitted,
		Row.Interactive.Completed,
		Row.Interactive.Panicked,
		Row.Interactive.Dropped,
		Row.Interactive.Rejected,
		Row.Interactive.Blocking,
		Row.Normal.Capacity,
		Row.Normal.Active,
		Row.Normal.Waiting,
		Row.Normal.Submitted,
		Row.Normal.Completed,
		Row.Normal.Panicked,
		Row.Normal.Dropped,
		Row.Normal.Rejected,
		Row.Normal.Blocking,
		Row.Background.Capacity,
		Row.Background.Active,
		Row.Background.Waiting,
		Row.Background.Submitted,
		Row.Background.Completed,
		Row.Background.Panicked,
		Row.Background.Dropped,
		Row.Background.Rejected,
		Row.Background.Blocking,
	)
}

/// Additive deterministic text lines for a `Pipeline::Row::Struct`'s summary
/// and per-stage status rows; `Print_Metrics` prints them before
/// `Pipeline_Row_Text`.
pub fn Pipeline_Row_Detail_Text(
	Row: &super::Metrics::Pipeline::Row::Struct,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	Lines.push(format!(
		"  pipeline: selection={} passed={} bypass={} summary={}",
		Row.Selection.as_deref().unwrap_or("-"),
		Row.Passed,
		Row.Bypass,
		Row.Summary,
	));

	Lines.push(format!(
		"  pipeline-savings: stages={} ran={} resumed={} failed={} hits={} misses={} repairs={} skips={} uncached={}",

		Row.Savings.Stages,

		Row.Savings.Ran,

		Row.Savings.Resumed,

		Row.Savings.Failed,

		Row.Savings.Hits,

		Row.Savings.Misses,

		Row.Savings.Repairs,

		Row.Savings.Skips,

		Row.Savings.Uncached,
	));

	if let Some(Prune) = &Row.Verification_Prune {
		for Each in &Prune.Namespaces {
			Lines.push(format!(
				"    pipeline-verification-prune-namespace {} stage={} scanned={} kept={} pruned={} corrupt={} failed={}",

				Each.Namespace,

				Each.Stage,

				Each.Scanned,

				Each.Kept,

				Each.Pruned,

				Each.Corrupt,

				Each.Failed,
			));
		}
	}

	if let Some(Shard) = &Row.Shard_Provenance {
		if let Some(Error) = Shard["error"].as_str() {
			Lines.push(format!("    pipeline-shard-provenance-error {Error}"));
		}

		if let Some(Root_All) = Shard["root_all"].as_str() {
			if !Root_All.is_empty() {
				Lines.push(format!(
					"    pipeline-shard-provenance-root-all root_all={Root_All}"
				));
			}
		}

		if let Some(Roots) = Shard["shards"].as_array() {
			for Each in Roots {
				Lines.push(format!(
					"    pipeline-shard-provenance-root shard={} root={}",
					Each["shard"].as_str().unwrap_or("-"),
					Each["root"].as_str().unwrap_or("-"),
				));
			}
		}

		if let Some(Outcomes) = Shard["shard_outcomes"].as_array() {
			for Each in Outcomes {
				Lines.push(format!(
					"    pipeline-shard-outcome stage={} name={} namespace={} cache={} why={} passed={}",

					Each["stage"].as_str().unwrap_or("-"),

					Each["name"].as_str().unwrap_or("-"),

					Each["namespace"].as_str().unwrap_or("-"),

					Each["cache"].as_str().unwrap_or("-"),

					Each["why"].as_str().unwrap_or("-"),

					Each["passed"].as_bool().unwrap_or(false),
				));

				if [
					"generator",
					"input_digest",
					"configuration_digest",
					"output_digest",
				]
				.iter()
				.any(|Key| Each.get(*Key).is_some())
				{
					Lines.push(format!(
						"    pipeline-shard-outcome-detail stage={} name={} generator={} input_digest={} configuration_digest={} output_digest={}",

						Each["stage"].as_str().unwrap_or("-"),

						Each["name"].as_str().unwrap_or("-"),

						Each["generator"].as_str().unwrap_or("-"),

						Each["input_digest"].as_str().unwrap_or("-"),

						Each["configuration_digest"].as_str().unwrap_or("-"),

						Each["output_digest"].as_str().unwrap_or("-"),
					));
				}
			}
		}

		if let Some(Outcomes) = Shard["certificate_outcomes"].as_array() {
			for Each in Outcomes {
				Lines.push(format!(
					"    pipeline-certificate-outcome stage={} name={} namespace={} cache={} why={} passed={} generator={} input_digest={} configuration_digest={} output_digest={}",

					Each["stage"].as_str().unwrap_or("-"),

					Each["name"].as_str().unwrap_or("-"),

					Each["namespace"].as_str().unwrap_or("-"),

					Each["cache"].as_str().unwrap_or("-"),

					Each["why"].as_str().unwrap_or("-"),

					Each["passed"].as_bool().unwrap_or(false),

					Each["generator"].as_str().unwrap_or("-"),

					Each["input_digest"].as_str().unwrap_or("-"),

					Each["configuration_digest"].as_str().unwrap_or("-"),

					Each["output_digest"].as_str().unwrap_or("-"),
				));
			}
		}

		if let Some(Cache) = Shard["certificate_cache"].as_object() {
			Lines.push(format!(
				"    pipeline-certificate-cache hits={} misses={} rechecks={} recorded={} certificates={}",

				Cache.get("Hits").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Cache.get("Misses").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Cache.get("Rechecks").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Cache.get("Recorded").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Cache
					.get("Certificates")
					.and_then(|Each| Each.as_array())
					.map(Vec::len)
					.unwrap_or(0),
			));

			if let Some(Rows) =
				Cache.get("Certificates").and_then(|Each| Each.as_array())
			{
				for Each in Rows {
					Lines.push(format!(
						"    pipeline-certificate-cache-row {} hits={} misses={} rechecks={} recorded={}",

						Each["Name"].as_str().unwrap_or("-"),

						Each["Hits"].as_u64().unwrap_or(0),

						Each["Misses"].as_u64().unwrap_or(0),

						Each["Rechecks"].as_u64().unwrap_or(0),

						Each["Recorded"].as_u64().unwrap_or(0),
					));
				}
			}
		}
	}

	if let Some(Certificate) = &Row.Certificate_Outcomes {
		if let Some(Collector) = Certificate["collector"].as_object() {
			Lines.push(format!(
				"    pipeline-certificate-collector hits={} misses={} rechecks={} recorded={} certificates={}",

				Collector.get("Hits").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Collector.get("Misses").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Collector.get("Rechecks").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Collector.get("Recorded").and_then(|Each| Each.as_u64()).unwrap_or(0),

				Collector
					.get("Certificates")
					.and_then(|Each| Each.as_array())
					.map(Vec::len)
					.unwrap_or(0),
			));

			if let Some(Rows) =
				Collector.get("Certificates").and_then(|Each| Each.as_array())
			{
				for Each in Rows {
					Lines.push(format!(
						"    pipeline-certificate-collector-row {} hits={} misses={} rechecks={} recorded={}",

						Each["Name"].as_str().unwrap_or("-"),

						Each["Hits"].as_u64().unwrap_or(0),

						Each["Misses"].as_u64().unwrap_or(0),

						Each["Rechecks"].as_u64().unwrap_or(0),

						Each["Recorded"].as_u64().unwrap_or(0),
					));
				}
			}
		}

		if let Some(Outcomes) = Certificate["outcomes"].as_array() {
			for Each in Outcomes {
				Lines.push(format!(
					"    pipeline-certificate-outcome stage={} name={} namespace={} cache={} why={} passed={} generator={} input_digest={} configuration_digest={} output_digest={}",

					Each["stage"].as_str().unwrap_or("-"),

					Each["name"].as_str().unwrap_or("-"),

					Each["namespace"].as_str().unwrap_or("-"),

					Each["cache"].as_str().unwrap_or("-"),

					Each["why"].as_str().unwrap_or("-"),

					Each["passed"].as_bool().unwrap_or(false),

					Each["generator"].as_str().unwrap_or("-"),

					Each["input_digest"].as_str().unwrap_or("-"),

					Each["configuration_digest"].as_str().unwrap_or("-"),

					Each["output_digest"].as_str().unwrap_or("-"),
				));
			}
		}
	}

	for Stage in &Row.Stages {
		Lines.push(format!(
			"    pipeline-stage {} label={} status={} cache={} why={} changed={} detail={}",

			Stage.Stage,

			Stage.Label,

			Stage.Status,

			Stage.Cache.as_deref().unwrap_or("-"),

			Stage.Why.as_deref().unwrap_or("-"),

			Stage.Changed,

			Stage.Detail,
		));
	}

	Lines
}

/// Additive deterministic detail lines for the cache row: remaining counter
/// fields plus one line per fact-cache shard row.
pub fn Cache_Row_Detail_Text(
	Cache: &super::Metrics::Cache::Row::Struct,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	Lines.push(format!(
		"  cache-detail: writes={} expired={} corrupt_removed={} temps={} objects={} leased_refused={} locked_refused={} pruned={} compaction_evaluations={} compactions={} compaction_skipped={} compaction_reclaimed_bytes={} compaction_last_reclaimable_bytes={} compaction_last_reclaimed_bytes={} garbage_removed={} garbage_errors={} migration_migrated={} migration_kept={} migration_undecodable={} migration_rolled_back={} migration_index_repaired={} migration_index_removed={} migration_manifest_repaired={} corruption_isolated={}",

		Cache.Writes,

		Cache.Expired,

		Cache.Corrupt_Removed,

		Cache.Temps,

		Cache.Objects,

		Cache.Leased_Refused,

		Cache.Locked_Refused,

		Cache.Pruned,

		Cache.Compaction_Evaluations,

		Cache.Compactions,

		Cache.Compaction_Skipped,

		Cache.Compaction_Reclaimed_Bytes,

		Cache.Compaction_Last_Reclaimable_Bytes,

		Cache.Compaction_Last_Reclaimed_Bytes,

		Cache.Garbage_Removed,

		Cache.Garbage_Errors,

		Cache.Migration_Migrated,

		Cache.Migration_Kept,

		Cache.Migration_Undecodable,

		Cache.Migration_Rolled_Back,

		Cache.Migration_Index_Repaired,

		Cache.Migration_Index_Removed,

		Cache.Migration_Manifest_Repaired,

		Cache.Corruption_Isolated,
	));

	for Shard in &Cache.Shards {
		Lines.push(format!(
			"    cache-shard {} compaction_evaluations={} compactions={} compaction_no_progress={} compaction_skipped={} compaction_failed={} compaction_reclaimed_bytes={} compaction_last_reclaimable_bytes={} compaction_last_reclaimed_bytes={} garbage_removed={} garbage_errors={} migration_migrated={} migration_kept={} migration_undecodable={} migration_rolled_back={} migration_index_repaired={} migration_index_removed={} migration_manifest_repaired={} corruption_isolated={}",

			Shard.Label,

			Shard.Compaction_Evaluations,

			Shard.Compactions,

			Shard.Compaction_No_Progress,

			Shard.Compaction_Skipped,

			Shard.Compaction_Failed,

			Shard.Compaction_Reclaimed_Bytes,

			Shard.Compaction_Last_Reclaimable_Bytes,

			Shard.Compaction_Last_Reclaimed_Bytes,

			Shard.Garbage_Removed,

			Shard.Garbage_Errors,

			Shard.Migration_Migrated,

			Shard.Migration_Kept,

			Shard.Migration_Undecodable,

			Shard.Migration_Rolled_Back,

			Shard.Migration_Index_Repaired,

			Shard.Migration_Index_Removed,

			Shard.Migration_Manifest_Repaired,

			Shard.Corruption_Isolated,
		));
	}

	Lines
}

/// Additive deterministic detail line for the remaining selection columns.
pub fn Selection_Row_Detail_Text(
	Selection: &super::Metrics::Selection::Row::Struct,
) -> String {
	let Plan = &Selection.Selection;

	format!(
		"  selection-detail: changed_files={} rows={} generators={} validators={} gates={} unit_tests={} vitest_tests={} scenarios={} probes={} shards={} selected_total={}",
		Plan.Changed_Files,
		Plan.Selected_Rows,
		Plan.Selected_Generators,
		Plan.Selected_Validators,
		Plan.Selected_Gates,
		Plan.Selected_Unit_Tests,
		Plan.Selected_Vitest_Tests,
		Plan.Selected_Scenarios,
		Plan.Selected_Probes,
		Plan.Selected_Shards,
		Plan.Selected_Total,
	)
}

/// Additive deterministic detail lines for the verification row: remaining
/// scalar counters plus per-test-why, per-outcome-stage, per-shard-root and
/// per-certificate-outcome rows carried by the report.
pub fn Verification_Row_Detail_Text(
	Verification: &super::Metrics::Verification::Row::Struct,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	Lines.push(format!(
		"  verification-detail: test_skips={} test_changed={} test_hit_wall={}ms test_rebuild_wall={}ms shard_wall={}ms scenario_rebuild_wall={}ms outcomes_hits={} outcomes_misses={} outcomes_repairs={} outcomes_skips={} outcomes_uncached={} outcomes_passed={} outcomes_failed={}",

		Verification.Test_Skips,

		Verification.Test_Changed,

		Verification.Test_Hit_Wall_Millis,

		Verification.Test_Rebuild_Wall_Millis,

		Verification.Shard_Wall_Millis,

		Verification.Scenario_Rebuild_Wall_Millis,

		Verification.Outcomes_Hits,

		Verification.Outcomes_Misses,

		Verification.Outcomes_Repairs,

		Verification.Outcomes_Skips,

		Verification.Outcomes_Uncached,

		Verification.Outcomes_Passed,

		Verification.Outcomes_Failed,
	));

	for Why in &Verification.Test_Why {
		Lines.push(format!(
			"    test-why reason={} count={}",
			Why.Reason, Why.Count,
		));
	}

	for Stage in &Verification.Outcome_Stages {
		Lines.push(format!(
			"    outcome-stage {} total={} hits={} misses={} passed={}",
			Stage.Stage, Stage.Total, Stage.Hits, Stage.Misses, Stage.Passed,
		));
	}

	for Root in &Verification.Shard_Roots {
		Lines
			.push(format!("    shard-root {} root={}", Root.Shard, Root.Root,));
	}

	for Shard in &Verification.Shard_Provenance {
		if Shard.Runs == 0 {
			Lines.push(format!(
				"    shard-provenance-idle {} root={} runs=0 hits={} misses={} uncached={} recomputed={} failed={} wall={}ms",

				Shard.Shard,

				Shard.Root,

				Shard.Hits,

				Shard.Misses,

				Shard.Uncached,

				Shard.Recomputed,

				Shard.Failed,

				Shard.Wall_Millis,
			));
		}
	}

	for Outcome in &Verification.Certificate_Outcomes {
		Lines.push(format!(
			"    certificate-outcome {} cache={} why={} passed={} input_digest={} output_digest={}",

			Outcome.Name,

			Outcome.Cache,

			Outcome.Why,

			Outcome.Passed,

			Outcome.Input_Digest,

			Outcome.Output_Digest,
		));
	}

	if let Some(Certificate) = &Verification.Certificate {
		for Row in &Certificate.Certificates {
			Lines.push(format!(
				"    certificate-row {} hits={} misses={} rechecks={} recorded={}",
				Row.Name, Row.Hits, Row.Misses, Row.Rechecks, Row.Recorded,
			));
		}
	}

	Lines
}

/// Additive deterministic detail line for the remaining fact-scan fields.
pub fn Fact_Row_Detail_Text(Fact: &super::Metrics::Fact::Struct) -> String {
	format!(
		"  fact-scan-detail: scanned={} skipped={} symbols_cached={} symbols_parsed={} bytes_cached={} cache_writes={} cache_errors={} pruned={} index_updates={} manifest_writes={} cache_enabled={} cache_read_only={} threads={} read_ms={} symbols_ms={} collect_ms={} merge_ms={}",
		Fact.Scanned,
		Fact.Skipped,
		Fact.Symbols_Cached,
		Fact.Symbols_Parsed,
		Fact.Bytes_Cached,
		Fact.Cache_Writes,
		Fact.Cache_Errors,
		Fact.Pruned,
		Fact.Index_Updates,
		Fact.Manifest_Writes,
		Fact.Cache_Enabled,
		Fact.Cache_Read_Only,
		Fact.Threads,
		Fact.Read_Ms,
		Fact.Symbols_Ms,
		Fact.Collect_Ms,
		Fact.Merge_Ms,
	)
}

/// Additive deterministic detail line for the remaining scanner-cache fields.
pub fn Scan_Row_Detail_Text(Scan: &super::Metrics::Scan::Struct) -> String {
	format!(
		"  scan-cache-detail: parsed_persisted_hits={} parsed_persisted_misses={} parsed_writes={} directory_persisted_hits={} directory_persisted_misses={} directory_writes={} gc_runs={} gc_removed={} gc_kept={} gc_errors={}",
		Scan.Parsed_Persisted_Hits,
		Scan.Parsed_Persisted_Misses,
		Scan.Parsed_Writes,
		Scan.Directory_Persisted_Hits,
		Scan.Directory_Persisted_Misses,
		Scan.Directory_Writes,
		Scan.Gc_Runs,
		Scan.Gc_Removed,
		Scan.Gc_Kept,
		Scan.Gc_Errors,
	)
}

/// Additive deterministic why-rebuilt lines for the package row histograms.
pub fn Package_Row_Why_Text(
	Package: &super::Metrics::Package::Row,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	for Why in &Package.Copy_Why {
		Lines.push(format!(
			"    package-why copy reason={} count={}",
			Why.Reason, Why.Count,
		));
	}

	for Why in &Package.Stage_Why {
		Lines.push(format!(
			"    package-why stage reason={} count={}",
			Why.Reason, Why.Count,
		));
	}

	Lines
}

/// Additive deterministic why-rebuilt lines for the documentation row
/// histogram.
pub fn Documentation_Row_Why_Text(
	Documentation: &::PerformanceDocumentation::Row,
) -> Vec<String> {
	Documentation
		.Why
		.iter()
		.map(|Why| {
			format!(
				"    documentation-why reason={} count={}",
				Why.Reason, Why.Count,
			)
		})
		.collect()
}

/// Additive deterministic detail lines for one stage row: remaining timing and
/// change fields plus per-why lines.
pub fn Stage_Row_Detail_Text(
	Stage: &super::Metrics::Stage::Row::Struct,
) -> Vec<String> {
	let mut Lines: Vec<String> = Vec::new();

	Lines.push(format!(
		"    stage-detail {} [{}] changed={} wall_max={}ms cpu={}ms peak_memory_max={} hit_wall={}ms rebuild_wall={}ms",

		Stage.Stage,

		Stage.Owner,

		Stage.Changed,

		Stage.Wall_Millis_Max,

		Stage.CPU_Millis,

		Stage.Peak_Memory_Max,

		Stage.Hit_Wall_Millis,

		Stage.Rebuild_Wall_Millis,
	));

	for Why in &Stage.Why {
		Lines.push(format!(
			"    stage-why reason={} count={}",
			Why.Reason, Why.Count,
		));
	}

	Lines
}

/// Additive deterministic detail line for the remaining test-selection fields.
pub fn Test_Selection_Detail_Text(
	Test: &super::Metrics::Selection::Test::Struct,
) -> String {
	format!(
		"  test-detail: changed_files={} unmapped_files={}",
		Test.Changed_Files, Test.Unmapped_Files,
	)
}

/// Additive deterministic text line exposing the report schema tag.
pub fn Schema_Text(Report: &super::Metrics::Report::Row::Struct) -> String {
	format!("schema: {}", Report.Schema)
}

/// Additive deterministic per-namespace lines for one verification prune
/// report; empty when the report carries no per-namespace rows.
pub fn Verification_Prune_Detail_Text(
	Prune: &crate::Validate::Incremental::Prune_Report,
) -> Vec<String> {
	Prune
		.Namespaces
		.iter()
		.map(|Each| {
			format!(
				"    verification-prune-namespace {} stage={} scanned={} kept={} pruned={} corrupt={} failed={}",

				Each.Namespace,

				Each.Stage,

				Each.Scanned,

				Each.Kept,

				Each.Pruned,

				Each.Corrupt,

				Each.Failed,
			)
		})
		.collect()
}

fn Print_Plan(JSON: bool) {
	if JSON {
		let Text = serde_json::to_string_pretty(
			&::PerformanceCore::Catalog::Plan_JSON(),
		)
		.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");

		return;
	}

	println!("performance benchmarks (relative basis-point budgets):");

	for Row in ::PerformanceCore::Catalog::Rows() {
		println!(
			"{} dimension={} unit={} tolerance={}bp/{}bp minSamples={} source={} extract={} - {}",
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
	Report: &Hosted::Stage::Budget::Report,

	JSON: bool,

	Location: &str,

	DryRun: bool,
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
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Root;
