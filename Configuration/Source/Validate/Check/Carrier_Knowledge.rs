//! # Validate::Check::Carrier_Knowledge: read-only audit over the seven persisted Container/Carrier knowledge families
//!
//! ## Contract
//!
//! - `Run(&Options::Struct) -> Report::Report`: resolves the Land store path
//!   and calls the canonical typed reader owner
//!   `Common::Knowledge::Carrier::Audit::Fn` (re-exported from
//!   `Store::Knowledge::Carrier::Audit`).
//! - Reports every returned finding as an `Error` row with its subject path; a
//!   clean store yields one `Pass` row.
//! - `Check_Findings` is the pure gate classification used by the negative
//!   control: any non-empty finding list is a failure (never silently dropped).
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn` as
//!   `carrier-knowledge`; negative control
//!   `NegativeControlRejectsCarrierKnowledgeFindings`.
//!
//! ## Limits
//!
//! - Read-only audit; no regeneration, no writes and no packaged probe.

/// Classifies audit findings into gate errors (any finding fails closed).
pub fn Check_Findings(Findings: &[String]) -> Vec<String> {
	Findings
		.iter()
		.filter(|Each| !Each.trim().is_empty())
		.map(|Each| format!("carrier-knowledge: {Each}"))
		.collect()
}

/// Runs the persisted Container/Carrier knowledge audit.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("carrier-knowledge");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	match Common::Knowledge::Carrier::Audit::Fn(&Store_Path) {
		Ok(Findings) => {
			let Errors = Check_Findings(&Findings);

			if Errors.is_empty() {
				Out.Pass(
					"carrier-knowledge",

					"all seven Container/Carrier knowledge families satisfy row, facet-subject, measurement-subject, channel-resolution, channel-identity and placeholder laws",
				);
			} else {
				for Error in Errors {
					Out.Error("carrier-knowledge", &Error);
				}
			}
		},

		Err(Why) => {
			Out.Error(
				"carrier-knowledge",
				&format!("Store::Knowledge::Carrier::Audit: {Why}"),
			)
		},
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn NegativeControlRejectsCarrierKnowledgeFindings() {
		assert!(Check_Findings(&[]).is_empty());

		let Findings = vec![String::from(
			"container `Container:1`: facet subject does not resolve",
		)];

		assert!(!Check_Findings(&Findings).is_empty());

		let Blank = vec![String::new()];

		assert!(Check_Findings(&Blank).is_empty());
	}
}

use ::ValidateModel::{Options, Report};
