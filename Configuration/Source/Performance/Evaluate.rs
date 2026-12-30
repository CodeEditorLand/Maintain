//! # Performance::Evaluate: relative budget evaluation over catalog rows
//!
//! ## Contract
//!
//! - `Sample_Map(&[Sample]) -> BTreeMap<String, Vec<u64>>`: indexes samples by
//!   benchmark ID.
//! - `Build_Samples(Rows, Values, Sources) -> Vec<Sample>`: projects recorded
//!   values into `Hosted::Stage::Budget::Sample` rows in catalog order.
//! - `Evaluate_Rows(Rows, Baseline, Measured) -> Vec<Evaluation_Row>`:
//!   evaluates each measured benchmark through `Hosted::Stage::Budget::Policy`
//!   with the row's relative basis-point tolerances and minimum sample count;
//!   missing baselines and too few samples are `Incomparable`, never
//!   regressions.
//! - `Build_Report(Rows, Baseline, Measured) -> Report`: assembles the one
//!   `Hosted::Stage::Budget::Report` (`land.performance.report/1`).
//! - `Check(&Report) -> Result<(), String>`: fails only when at least one row
//!   is `Regressed`, naming benchmark, medians, ratio basis points and
//!   tolerance; returns `Ok` for `Within`, `Improved` and `Incomparable` rows.
//!
//! ## Limits
//!
//! - Pure evaluation: no file I/O, environment reads or orchestration.

/// Index samples by benchmark ID.
pub fn Sample_Map(
	Samples:&[Hosted::Stage::Budget::Sample],
) -> std::collections::BTreeMap<String, Vec<u64>> {
	let mut Out = std::collections::BTreeMap::new();

	for Each in Samples {
		Out.insert(Each.Benchmark.clone(), Each.Values.clone());
	}

	Out
}

/// Project recorded values into structured samples in catalog order.
pub fn Build_Samples(
	Rows:&[super::Model::Benchmark],

	Values:&std::collections::BTreeMap<String, Vec<u64>>,

	Sources:&std::collections::BTreeMap<String, Vec<String>>,
) -> Vec<Hosted::Stage::Budget::Sample> {
	let mut Out = Vec::new();

	for Row in Rows {
		let Some(Sample_Values) = Values.get(Row.ID) else {
			continue;
		};

		if Sample_Values.is_empty() {
			continue;
		}

		let Source =
			Sources.get(Row.ID).map(|Each| Each.join("; ")).unwrap_or_default();

		Out.push(Hosted::Stage::Budget::Sample {
			Benchmark:Row.ID.to_string(),

			Dimension:Row.Dimension.As_Str().to_string(),

			Unit:Row.Unit.to_string(),

			Values:Sample_Values.clone(),

			Source,
		});
	}

	Out
}

/// Evaluate every measured catalog row against the baseline samples.
pub fn Evaluate_Rows(
	Rows:&[super::Model::Benchmark],

	Baseline:&std::collections::BTreeMap<String, Vec<u64>>,

	Measured:&std::collections::BTreeMap<String, Vec<u64>>,
) -> Vec<Hosted::Stage::Budget::Evaluation_Row> {
	let mut Out = Vec::new();

	for Row in Rows {
		let Some(Measured_Values) = Measured.get(Row.ID) else {
			continue;
		};

		if Measured_Values.is_empty() {
			continue;
		}

		let Baseline_Values = Baseline.get(Row.ID).cloned().unwrap_or_default();

		let Policy = Hosted::Stage::Budget::Policy::New(
			Row.Regression_Basis_Points,
			Row.Improvement_Basis_Points,
			Row.Minimum_Samples,
		);

		let Evaluation =
			Policy.Evaluate_Samples(&Baseline_Values, Measured_Values);

		Out.push(Hosted::Stage::Budget::Evaluation_Row {
			Benchmark:Row.ID.to_string(),

			Dimension:Row.Dimension.As_Str().to_string(),

			Unit:Row.Unit.to_string(),

			Baseline:Baseline_Values,

			Measured:Measured_Values.clone(),

			Evaluation,
		});
	}

	Out
}

/// Assemble one structured report from baseline and measured samples.
pub fn Build_Report(
	Rows:&[super::Model::Benchmark],

	Baseline:Vec<Hosted::Stage::Budget::Sample>,

	Measured:Vec<Hosted::Stage::Budget::Sample>,
) -> Hosted::Stage::Budget::Report {
	let Baseline_Map = Sample_Map(&Baseline);

	let Measured_Map = Sample_Map(&Measured);

	let Evaluations = Evaluate_Rows(Rows, &Baseline_Map, &Measured_Map);

	Hosted::Stage::Budget::Report::New(Baseline, Measured, Evaluations)
}

/// Fail only on meaningful regressions; summarize every regressed row.
pub fn Check(Report:&Hosted::Stage::Budget::Report) -> Result<(), String> {
	let Regressions = Report.Regressions();

	if Regressions.is_empty() {
		return Ok(());
	}

	let mut Parts:Vec<String> = Vec::new();

	for Row in Regressions.iter().take(8) {
		let Baseline =
			Hosted::Stage::Budget::Median(&Row.Baseline).unwrap_or(0);

		let Measured =
			Hosted::Stage::Budget::Median(&Row.Measured).unwrap_or(0);

		let Ratio = Row
			.Evaluation
			.Ratio_Basis_Points
			.map(|Each| format!("{Each}bp"))
			.unwrap_or_else(|| String::from("-bp"));

		Parts.push(format!(
			"{} baseline={} measured={} ratio={} tolerance={}bp",
			Row.Benchmark,
			Baseline,
			Measured,
			Ratio,
			Row.Evaluation.Tolerance_Basis_Points
		));
	}

	let Extra = Regressions.len().saturating_sub(Parts.len());

	let Suffix =
		if Extra > 0 { format!("; +{Extra} more") } else { String::new() };

	Err(format!("performance regression(s): {}{Suffix}", Parts.join("; ")))
}
