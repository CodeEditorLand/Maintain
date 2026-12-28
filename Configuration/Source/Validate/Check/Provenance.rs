//! # Validate::Check::Provenance: generated-artifact provenance and digest freshness
//!
//! ## Contract
//!
//! - `Run`: call `Provenance::Check::Fn(&Root)` and report every provenance
//!   finding as an `Error` with its exact regeneration command; report one
//!   `Pass` when no finding remains. Findings carry a typed
//!   `Provenance::Check::Kind` (stale, drifted, missing, extra, unknown,
//!   invalid, metadata, header, coverage). One `Info` row reports
//!   `Provenance::Check::Coverage`: certificate-covered, gate-covered,
//!   directive-only and uncovered ledger rows.
//! - `MUST NOT` write; `Maintain Provenance` owns the manifest write and
//!   `Maintain Provenance --Check` owns the standalone exit status.
//!
//! ## Limits
//!
//! - Digest freshness proves bytes did not change since the manifest was
//!   written; each generator's own validator keeps its semantic checks.

use crate::Validate::{Options, Report};

/// Run the provenance validator.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("provenance");

	match crate::Provenance::Check::Fn(&Root) {
		Err(Error) => Report.Error("read provenance", &Error),

		Ok(Findings) => {
			if Findings.is_empty() {
				Report.Pass(
					"generated artifact provenance and digests are fresh",

					"",
				);
			} else {
				for Each in &Findings {
					Report.Error(
						&format!("provenance {} [{}]", Each.ID, Each.Kind),

						&format!(
							"{}: {} (regen: {})",

							Each.Path, Each.Detail, Each.Regen
						),
					);
				}

				Report.Info(
					"regenerate the manifest after intentional changes",

					crate::Provenance::Contract::Regen_Command,
				);
			}
		},
	}

	match crate::Provenance::Check::Coverage(&Root) {
		Ok(Coverage) => {
			Report.Info(
				"generated artifact coverage",

				&format!(
					"{} certificate-covered, {} gate-covered, {} \
					 directive-only, {} uncovered",
					Coverage.Certificate,

					Coverage.Gate,

					Coverage.Directive,

					Coverage.Uncovered.len()
				),
			);
		},

		Err(Error) => Report.Error("read artifact coverage", &Error),
	}

	Report
}
