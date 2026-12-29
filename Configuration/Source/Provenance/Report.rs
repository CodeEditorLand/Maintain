//! # Provenance::Report: human and machine reports for the provenance command
//!
//! ## Contract
//!
//! - `Text`: line-oriented report naming every finding with its kind, row id,
//!   path, detail and exact regeneration command.
//! - `JSON`: `{ ok, groups, changed, findings }` for `--JSON`.
//!
//! ## Limits
//!
//! - Presentation only; `Check` owns the findings.

use super::Check::Finding;

/// Render the line-oriented report.
pub fn Text(
	Findings:&[Finding],

	Groups:usize,

	Changed:bool,

	Check:bool,
) -> String {
	let mut Out = String::new();

	let _ = write!(
		Out,
		"provenance: {Groups} generator/artifact group(s), {} finding(s)\n",
		Findings.len()
	);

	for Each in Findings {
		let _ = write!(
			Out,
			"[{}] {} {}: {}\n  regen: {}\n",
			Each.Kind, Each.ID, Each.Path, Each.Detail, Each.Regen
		);
	}

	if Findings.is_empty() {
		if Check {
			Out.push_str("provenance is fresh\n");
		} else if Changed {
			Out.push_str("provenance manifest updated\n");
		} else {
			Out.push_str("provenance manifest unchanged\n");
		}
	}

	Out
}

/// Render the `--JSON` report.
pub fn JSON(
	Findings:&[Finding],

	Groups:usize,

	Changed:bool,
) -> serde_json::Value {
	serde_json::json!({
		"changed": Changed,
		"findings": Findings,
		"groups": Groups,
		"ok": Findings.is_empty(),
	})
}

use std::fmt::Write as _;
