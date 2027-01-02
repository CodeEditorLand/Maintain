//! # Performance::Gate: regression gate over the recorded performance report
//!
//! ## Contract
//!
//! - `Check(Root) -> Result<(), String>`: validates the `Catalog` invariants
//!   (relative basis-point tolerances, dimension coverage, source/extractor
//!   pairs, unique IDs), evaluates the stored unified metrics report against
//!   its stored baseline through `Metrics::Check::Fn` when both exist, then when
//!   the `performance/report` stage-cache entry exists reads it through
//!   `PerformanceCore::Store::Read`, recomputes every evaluation from the
//!   recorded measured samples and the accepted `performance/baseline` entry
//!   (or the report's embedded baseline when that entry is absent) through
//!   `Evaluate::Evaluate_Rows`, and fails only on `Regressed` rows.
//! - A missing report or baseline is not a regression: measurement is deferred
//!   under the build hold and clean checkouts carry no recorded traces; a
//!   corrupt report or catalog finding fails.
//! - `MUST` be read-only: reads the catalog and stored reports only, never
//!   writes traces, baselines, reports or builds.
//!
//! ## Limits
//!
//! - The gate evaluates recorded traces; it does not run benchmarks. Run the
//!   existing owner commands recorded in `PerformanceCore::Contract` in the
//!   authorized verification phase to refresh `performance/report`.

/// Validate the benchmark catalog and check recorded performance reports.
pub fn Check(Root: &std::path::Path) -> Result<(), String> {
	let Findings = ::PerformanceCore::Catalog::Validate();

	if !Findings.is_empty() {
		return Err(format!("performance catalog: {}", Findings.join("; ")));
	}

	super::Metrics::Check::Fn(Root)?;

	let Baseline = ::PerformanceCore::Store::Read(
		Root,
		::PerformanceCore::Contract::Baseline_Name,
	)?;

	let Current = ::PerformanceCore::Store::Read(
		Root,
		::PerformanceCore::Contract::Report_Name,
	)?;

	let Some(Current) = Current else {
		return Ok(());
	};

	let Baseline_Map = match &Baseline {
		Some(Each) => ::PerformanceCore::Evaluate::Sample_Map(&Each.Measured),

		None => ::PerformanceCore::Evaluate::Sample_Map(&Current.Baseline),
	};

	let Measured_Map =
		::PerformanceCore::Evaluate::Sample_Map(&Current.Measured);

	let Evaluations = ::PerformanceCore::Evaluate::Evaluate_Rows(
		::PerformanceCore::Catalog::Rows(),
		&Baseline_Map,
		&Measured_Map,
	);

	let Evaluated = Hosted::Stage::Budget::Report::New(
		Current.Baseline.clone(),
		Current.Measured.clone(),
		Evaluations,
	);

	::PerformanceCore::Evaluate::Check(&Evaluated)
}
