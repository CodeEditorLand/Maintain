//! # Validate::Check::Verification_Matrix: typed verification matrix coverage validator
//!
//! ## Contract
//!
//! - `Run(&Options::Struct) -> Report::Report`: derives the typed verification
//!   matrix from `crate::VerificationMatrix::Rows` (the authored invariant rows
//!   plus the generated validator/derivation-gate coverage rows), runs
//!   `VerificationMatrix::Gate::Check` against the selected root and reports
//!   every coverage/reference failure as an `Error` row.
//! - On success it emits one `Pass` row carrying the coverage summary (`rows`,
//!   kinds, gates, tests, probes, evidence, negative controls).
//! - `Registry::Gaps` entries are reported as `Info` rows naming the missing
//!   check so the validator surfaces missing-check findings without pretending
//!   they are covered.
//! - `MUST` be read-only and never launch a packaged probe.
//!
//! ## Limits
//!
//! - The gate owns the reference checks; this module is only the
//!   `Validate::Registry` adapter, so `Maintain Validate --Only
//!   verification-matrix` and the aggregated validation run share one gate.

/// Run the verification matrix validator.
pub fn Run(
	Options:&::ValidateModel::Options::ValidateModelOptionsRow,
) -> ::ValidateModel::Report::Report {

	let mut Report =
		::ValidateModel::Report::Report::New("verification-matrix");

	let Root = Options.Root_Path();

	let Matrix = ::VerificationMatrix::Evaluate::Derive(
		crate::VerificationMatrix::Rows(),

		::VerificationMatrix::Registry::Gaps(),
	);

	match crate::VerificationMatrix::Gate::Check(&Root) {
		Ok(()) => {
			Report.Pass("matrix-coverage", &Matrix.Coverage.Summary());
		},

		Err(Why) => {
			for Line in Why.lines() {
				Report.Error("matrix-coverage", Line);
			}
		},
	}

	for Gap in Matrix.Gaps {
		let Module = match Gap.Module.is_empty() {
			true => "-",

			false => Gap.Module,
		};

		Report.Info(
			"matrix-gap",

			&format!(
				"{}: {} (module: {}; {})",

				Gap.ID, Gap.Statement, Module, Gap.Reason
			),
		);
	}

	Report
}
