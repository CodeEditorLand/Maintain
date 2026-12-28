//! # DecisionPolicy::Gate: strict classification and freshness gate
//!
//! ## Contract
//!
//! - `Check(Root)`: derives the decision policy through `Derive::Fn`, runs
//!   `Validate_Fn(&Output, true)` and rejects any `Error` finding (including
//!   unclassified RPC methods, duplicate keys, empty provenance and summary
//!   drift). Then compares every rendered artifact with the bytes on disk and
//!   refuses missing or stale files with the exact regeneration command.
//! - Read-only: never writes an artifact or a fact.
//!
//! ## Limits
//!
//! - Wired as `Gate::Derivation::DecisionPolicyCheck` and as the catalog row's
//!   `Gate` when the domain is registered; until then it is callable from
//!   `Maintain DecisionPolicy --Check` once that verb is added.

use std::path::Path;

/// Regeneration command named by every stale or missing artifact refusal.
pub const Regen:&str = "cargo run -q -p Maintain -- DecisionPolicy";

/// Run the strict classification gate and artifact freshness check.
///
/// # Errors
///
/// Returns the joined error findings and stale/missing artifact paths.
pub fn Check(Root:&Path) -> Result<(), String> {
	let Output = super::Derive::Fn(Root)?;

	let Findings:Vec<super::Model::Finding> =
		super::Derive::Validate_Fn(&Output, true)
			.into_iter()
			.filter(|Each| Each.Severity == "Error")
			.collect();

	if !Findings.is_empty() {
		let Joined = Findings
			.iter()
			.map(|Each| format!("{}: {}", Each.Code, Each.Message))
			.collect::<Vec<String>>()
			.join("; ");

		return Err(format!("decision policy rejected: {Joined}"));
	}

	let mut Stale:Vec<String> = Vec::new();

	for Each in
		super::Render::Artifacts(&super::Derive::Input::New(Root), &Output)
	{
		let OnDisk = std::fs::read_to_string(&Each.Path).ok();

		if OnDisk.as_deref() != Some(Each.Text.as_str()) {
			Stale.push(Each.Path.display().to_string());
		}
	}

	if !Stale.is_empty() {
		return Err(format!(
			"decision policy artifacts stale or missing ({}); regenerate with: {Regen}",
			Stale.join(", ")
		));
	}

	Ok(())
}
