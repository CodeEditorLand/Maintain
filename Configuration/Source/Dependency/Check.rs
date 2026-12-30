//! # Dependency::Check: the `dependency-pins` validator entry
//!
//! ## Contract
//!
//! - `Run(Root) -> Report::Report`: validate the static manifest, run
//!   `Drift::Fn(Root)`, map every `Error` to `Report::Error`, every `Warning`
//!   to `Report::Warn` and every `Info` to `Report::Info`, and add one
//!   provenance `Info` row.
//! - `MUST` push a `Pass` row only when there is neither an error nor a
//!   warning; a warning fails `--Strict`.
//! - MUST NOT write anything or run cargo or Node.
//!
//! ## Limits
//!
//! - The drift logic lives in `Drift`; this module only adapts it to the
//!   shared report.

/// Run the dependency-pin drift check.
pub fn Run(Root:&Path) -> Report::Report {
	let mut Report = Report::Report::New("dependency-pins");

	let Summary = Drift::Fn(Root);

	for Finding in &Summary.Findings {
		match Finding.Severity {
			Severity::Error => Report.Error(&Finding.Check, &Finding.Detail),

			Severity::Warning => Report.Warn(&Finding.Check, &Finding.Detail),

			Severity::Info => Report.Info(&Finding.Check, &Finding.Detail),
		}
	}

	let Provenance = Provenance::Fn(Root);

	let Missing = Provenance
		.Targets
		.iter()
		.filter(|Each| Each.SHA256.is_none())
		.count();

	Report.Info(
		"provenance",

		&format!(
			"{} manifest digest {}; {} target(s), {} missing",
			Provenance.Schema,
			Provenance.Manifest,
			Provenance.Targets.len(),
			Missing
		),
	);

	let Errors = Summary
		.Findings
		.iter()
		.filter(|Each| Each.Severity == Severity::Error)
		.count();

	let Warnings = Summary
		.Findings
		.iter()
		.filter(|Each| Each.Severity == Severity::Warning)
		.count();

	if Errors == 0 && Warnings == 0 {
		Report.Pass(
			"dependency pins",

			&format!(
				"{} crate pin(s), {} extension pin(s) and {} gitlink(s) agree with the manifest",
				Summary.Crate_Pins, Summary.Extensions, Summary.Gitlinks
			),
		);
	}

	Report
}

use std::path::Path;

use crate::Dependency::Drift::Severity;
use crate::Dependency::{Drift, Provenance};
use ::ValidateModel::Report;
