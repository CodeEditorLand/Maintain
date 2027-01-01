//! # Provenance::Report: human and machine reports for the provenance command
//!
//! ## Contract
//!
//! - `Text`: line-oriented report naming every finding with its kind, row id,
//!   path, detail and exact regeneration command.
//! - `JSON`: `{ ok, groups, changed, findings }` for `--JSON`.
//! - `Text_With` / `JSON_With`: the same report with optional per-shard
//!   verification rows (`Provenance::Shard::Shard_Result`) appended; the
//!   existing `Text`/`JSON` stay byte-identical when no shard rows are passed.
//!
//! ## Limits
//!
//! - Presentation only; `Check` owns the findings.

use super::Check::Finding;

/// Render the line-oriented report.
pub fn Text(
	Findings: &[Finding],

	Groups: usize,

	Changed: bool,

	Check: bool,
) -> String {
	Text_With(Findings, Groups, Changed, Check, &[])
}

/// Render the line-oriented report with per-shard verification rows.
pub fn Text_With(
	Findings: &[Finding],

	Groups: usize,

	Changed: bool,

	Check: bool,

	Shards: &[super::Shard::Shard_Result],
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

	for Each in Shards {
		let _ = write!(
			Out,
			"shard {} {} cache={} root={} digest={} members={}\n",
			Each.Shard,
			match Each.Passed {
				true => "ok",
				false => "failed",
			},
			Each.Cache.As_Str(),
			Each.Root,
			Each.Digest,
			Each.Members
		);
	}

	Out
}

/// Render the `--JSON` report.
pub fn JSON(
	Findings: &[Finding],

	Groups: usize,

	Changed: bool,
) -> serde_json::Value {
	JSON_With(Findings, Groups, Changed, &[])
}

/// Render the `--JSON` report with per-shard verification rows.
pub fn JSON_With(
	Findings: &[Finding],

	Groups: usize,

	Changed: bool,

	Shards: &[super::Shard::Shard_Result],
) -> serde_json::Value {
	if Shards.is_empty() {
		return serde_json::json!({
			"changed": Changed,
			"findings": Findings,
			"groups": Groups,
			"ok": Findings.is_empty(),
		});
	}

	serde_json::json!({
		"changed": Changed,
		"findings": Findings,
		"groups": Groups,
		"ok": Findings.is_empty(),
		"shards": Shards.iter().map(|Each| Each.To_JSON()).collect::<Vec<_>>(),
	})
}

use std::fmt::Write as _;
