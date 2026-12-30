//! # Performance::Gate: regression gate over the recorded performance report
//!
//! ## Contract
//!
//! - `Check(Root) -> Result<(), String>`: validates the `Catalog` invariants
//!   (relative basis-point tolerances, dimension coverage, source/extractor
//!   pairs, unique IDs), evaluates the stored unified metrics report against
//!   its stored baseline through `Metrics::Check` when both exist, then when
//!   the `performance/report` stage-cache entry exists reads it through
//!   `Performance::Store::Read`, recomputes every evaluation from the recorded
//!   measured samples and the accepted `performance/baseline` entry (or the
//!   report's embedded baseline when that entry is absent) through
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
//!   existing owner commands recorded in `Performance::Contract` in the
//!   authorized verification phase to refresh `performance/report`.

/// Validate the benchmark catalog and check recorded performance reports.
pub fn Check(Root:&std::path::Path) -> Result<(), String> {
	let Findings = super::Catalog::Validate();

	if !Findings.is_empty() {
		return Err(format!("performance catalog: {}", Findings.join("; ")));
	}

	super::Metrics::Check(Root)?;

	let Baseline = super::Store::Read(Root, super::Contract::Baseline_Name)?;

	let Current = super::Store::Read(Root, super::Contract::Report_Name)?;

	let Some(Current) = Current else {
		return Ok(());
	};

	let Baseline_Map = match &Baseline {
		Some(Each) => super::Evaluate::Sample_Map(&Each.Measured),

		None => super::Evaluate::Sample_Map(&Current.Baseline),
	};

	let Measured_Map = super::Evaluate::Sample_Map(&Current.Measured);

	let Evaluations = super::Evaluate::Evaluate_Rows(
		super::Catalog::Rows(),
		&Baseline_Map,
		&Measured_Map,
	);

	let Evaluated = Hosted::Stage::Budget::Report::New(
		Current.Baseline.clone(),
		Current.Measured.clone(),
		Evaluations,
	);

	super::Evaluate::Check(&Evaluated)
}
