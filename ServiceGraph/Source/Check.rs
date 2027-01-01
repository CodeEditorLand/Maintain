//! # ServiceGraph::Check: shared Validate-harness adapter
//!
//! ## Contract
//!
//! - `Run(Root) -> ValidateModel::Report::Report`: run `Validate::Fn` with
//!   default options over `Root` and project every finding into the shared
//!   report: `error` -> `Error`, `warning` -> `Warning`, plus one summary
//!   `Pass` row when there are no errors. Refuses an analysis error as an
//!   `Error` row.
//! - No finding is filtered or suppressed; the one stale-fact
//!   `di-unresolved-registration` error must fail the harness until Rest facts
//!   are refreshed at the root.
//!
//! ## Limits
//!
//! - Uses `Witness:true` (the default); KnowledgeDCE's own stage uses
//!   `Witness:false`.
//! - Registered in `Validate::Registry` by the Validate owner; this module only
//!   supplies the adapter.

/// Run the static service-graph check and return a shared Validate report.
pub fn Run(Root: &std::path::Path) -> ::ValidateModel::Report::Report {

	let mut Report = ::ValidateModel::Report::Report::New("service-graph");

	match crate::Validate::Fn(
		Root,

		&crate::Options::ServiceGraphOptionsRow::default(),
	) {
		Ok(Result) => {
			let Errors = Result
				.Findings
				.iter()
				.filter(|Finding| Finding.severity == "error")
				.count();

			let Warnings = Result
				.Findings
				.iter()
				.filter(|Finding| Finding.severity == "warning")
				.count();

			for Finding in &Result.Findings {
				match Finding.severity.as_str() {
					"error" => Report.Error(&Finding.id, &Finding.message),

					_ => Report.Warn(&Finding.id, &Finding.message),
				}
			}

			let Detail = format!(
				"{} services, {} registrations, {} findings ({} errors, {} warnings)",

				Result.Summary.facts.services,

				Result.Summary.workbench.registrations,

				Result.Findings.len(),

				Errors,

				Warnings
			);

			match Errors == 0 {
				true => Report.Pass("service-graph", &Detail),

				false => {},
			}
		},

		Err(Why) => Report.Error("analysis", &Why),
	}

	Report
}
