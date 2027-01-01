//! # Mine::IgnoreRow: one `Ignore` decision row for a mined motif
//!
//! ## Contract
//!
//! - `Fn(<Motif>, <Why>) -> Store::Workflow::Decision::Type`: one `Ignore`
//!   decision row (`Gate: "review"`, `ID: "Ignore-<Motif>"`, `Kind: "Ignore"`).
//! - `MUST` derive the ID as `Ignore-<Motif>` so a re-triage replaces the same
//!   row (mechanism: `format!`).
//!
//! ## Limits
//!
//! - Builds the row only; it does not write it.

/// One `Ignore` decision row for a mined motif.
pub fn Fn(Motif: &str, Why: &str) -> Store::Workflow::Decision::Type {

	Store::Workflow::Decision::Type {
		Gate: String::from("review"),

		ID: format!("Ignore-{Motif}"),

		Kind: String::from("Ignore"),

		Subject: Motif.to_string(),

		Why: Why.to_string(),
	}
}
