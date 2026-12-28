//! # ContributionGraph::DCE::Render: the typed Rust liveness table Rest compiles in
//!
//! ## Contract
//!
//! - `Rust(&Plan) -> String`: deterministic Rust source for
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs`: schema,
//!   policy, graph and plan digests, candidate/kept counts, the typed `Row`
//!   struct, the sorted `ROWS` table and the `ELIGIBLE` locator list.
//! - `MUST` emit identical text for identical plans (mechanism: row order is
//!   the plan's sorted order and every literal is Rust-debug escaped).
//! - `MUST` take the static Rust scaffolding from the real
//!   `Render/Rust.template` asset through `crate::Render::Template::Fill`.
//! - Refuses nothing: an empty plan renders empty `ROWS` and `ELIGIBLE`.
//!
//! ## Limits
//!
//! - The table is data only: the keep/blank decision over the compiled tree is
//!   Rest's `Disable::Liveness::Guard`, which is why `ELIGIBLE` is advisory
//!   until the guard runs.

use std::fmt::Write as _;

use super::Plan::{Candidate, Plan, Row as PlanRow};

/// Render one plan row as a Rust `Row { ... }` literal.
fn Row_Literal(Row:&PlanRow) -> String {

	format!(
		"\tRow {{ Module: {:?}, Compiled: {:?}, Kind: {:?}, Confidence: {:?}, Disposition: {:?}, Reason: {:?} }},\n",

		Row.Module,

		Row.Compiled,

		Row.Kind,

		Row.Confidence,

		Row.Disposition,

		Row.Reason
	)
}

/// Render the deterministic Rust liveness table.
pub fn Rust(Plan:&Plan) -> String {

	let mut Rows = String::new();

	for Row in &Plan.Rows {
		Rows.push_str(&Row_Literal(Row));
	}

	let mut Eligible = String::new();

	for Row in &Plan.Rows {
		if Row.Disposition == Candidate {
			let _ = writeln!(Eligible, "\t{:?},", Row.Compiled);
		}
	}

	let Schema = format!("{:?}", Plan.Schema);

	let Policy = format!("{:?}", Plan.Policy);

	let GraphDigest = format!("{:?}", Plan.GraphDigest);

	let PlanDigest = format!("{:?}", Plan.Digest);

	let Candidates = Plan.Candidates.to_string();

	let Kept = Plan.Kept.to_string();

	let mut Out = String::new();

	Out.push_str(&Hosted::Provenance::Line::Versioned::Fn(
		"Maintain ContributionGraph",

		"contribution-graph/1",
	));

	Out.push('\n');

	Out.push_str(&crate::Render::Template::Fill(
		include_str!("Render/Rust.template"),

		&[
			("SCHEMA", Schema.as_str()),

			("POLICY", Policy.as_str()),

			("GRAPH_DIGEST", GraphDigest.as_str()),

			("PLAN_DIGEST", PlanDigest.as_str()),

			("CANDIDATES", Candidates.as_str()),

			("KEPT", Kept.as_str()),

			("ROWS", Rows.as_str()),

			("ELIGIBLE", Eligible.as_str()),
		],
	));

	Out
}
