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
//! - Refuses nothing: an empty plan renders empty `ROWS` and `ELIGIBLE`.
//!
//! ## Limits
//!
//! - The table is data only: the keep/blank decision over the compiled tree is
//!   Rest's `Disable::Liveness::Guard`, which is why `ELIGIBLE` is advisory
//!   until the guard runs.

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
	let mut Out = String::new();

	Out.push_str(&Hosted::Provenance::Line::Versioned::Fn(
		"Maintain ContributionGraph",
		"contribution-graph/1",
	));

	Out.push('\n');

	Out.push_str(
		"//! # ContributionLiveness: generated contribution liveness table for Rest's build-time DCE\n//!\n//! Regenerate: `cargo run -q -p Maintain -- ContributionGraph Emit`.\n\n",
	);

	Out.push_str(&format!(
		"/// Schema tag of the generated contribution liveness table.\npub const SCHEMA:&str = {:?};\n\n",
		Plan.Schema
	));

	Out.push_str(&format!(
		"/// Policy version shared with Rest's compiled-tree guard.\npub const POLICY:&str = {:?};\n\n",
		Plan.Policy
	));

	Out.push_str(&format!(
		"/// Digest of the contribution graph the plan was derived from.\npub const GRAPH_DIGEST:&str = {:?};\n\n",
		Plan.GraphDigest
	));

	Out.push_str(&format!(
		"/// SHA-256 of the canonical plan rows.\npub const PLAN_DIGEST:&str = {:?};\n\n",
		Plan.Digest
	));

	Out.push_str(&format!(
		"/// High-confidence workbench-module rows whose graph disposition is `Candidate`.\npub const CANDIDATES:usize = {};\n\n",
		Plan.Candidates
	));

	Out.push_str(&format!(
		"/// High-confidence workbench-module rows kept by a graph-provable rule.\npub const KEPT:usize = {};\n\n",
		Plan.Kept
	));

	Out.push_str(
		"/// One High-confidence workbench-module prune candidate and its graph disposition.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Row {\n\t/// The original module id (the `.ts` source path in the graph).\n\tpub Module:&'static str,\n\n\t/// The compiled `.js` locator Rest matches, or `Module` when unsupported.\n\tpub Compiled:&'static str,\n\n\t/// Prune-candidate kind (`WorkbenchModule`).\n\tpub Kind:&'static str,\n\n\t/// Prune-candidate confidence (`High`).\n\tpub Confidence:&'static str,\n\n\t/// `Candidate` or `Kept`.\n\tpub Disposition:&'static str,\n\n\t/// Stable kebab-case reason.\n\tpub Reason:&'static str,\n}\n\n",
	);

	Out.push_str(
		"/// Every High-confidence workbench-module prune candidate, sorted by `Module`.\npub const ROWS:&[Row] = &[\n",
	);

	for Row in &Plan.Rows {
		Out.push_str(&Row_Literal(Row));
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// The compiled locators whose graph disposition is `Candidate`; Rest's\n/// compiled-tree importer guard makes the final keep/blank decision.\npub const ELIGIBLE:&[&str] = &[\n",
	);

	for Row in &Plan.Rows {
		if Row.Disposition == Candidate {
			Out.push_str(&format!("\t{:?},\n", Row.Compiled));
		}
	}

	Out.push_str("];\n");

	Out
}
