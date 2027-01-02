//! # ContributionGraph::DCE::Render: render the typed Rust liveness table `ContributionLiveness.rs` Rest compiles in
//!
//! ## Contract
//!
//! - `Rust(&Plan) -> String`: deterministic Rust source for
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs`: schema,
//!   policy, graph and plan digests, candidate/kept counts, the typed `Row`
//!   struct, one shared string pool plus positional columns decoded by a thin
//!   `const fn` builder for the sorted `ROWS` table and the `ELIGIBLE` locator
//!   list.
//! - `MUST` emit identical text for identical plans (mechanism: row order is
//!   the plan's sorted order and every pool literal is Rust-debug escaped).
//! - `MUST` take the static Rust scaffolding from the real
//!   `Render/Rust.template` asset through
//!   `::Generator::Render::Template::Fill`.
//! - Refuses nothing: an empty plan renders empty `ROWS` and `ELIGIBLE`.
//!
//! ## Limits
//!
//! - The table is data only: the keep/blank decision over the compiled tree is
//!   Rest's `Disable::Liveness::Guard`, which is why `ELIGIBLE` is advisory
//!   until the guard runs. Owner/regeneration is `Maintain.ContributionGraph`
//!   (`cargo run -q -p Maintain -- ContributionGraph Emit`); the packed
//!   projection is compiled into Rest and is not a `Store::Derived`/redb
//!   lookup.

use bbtree::unsync::BBTreeMap;

use super::Plan::{Candidate, Plan};

/// Intern one liveness string in the shared pool, returning its index.
fn Intern(
	Pool: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, usize>,

	Text: &str,
) -> usize {
	if let Some(At) = Seen.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Seen.insert(Text.to_string(), At);

	At
}

/// Render one column or index list as tab-indented Rust array elements.
fn Lines(Values: &[String]) -> String {
	let mut Out = String::new();

	for Each in Values {
		Out.push('\t');

		Out.push_str(Each);

		Out.push_str(",\n");
	}

	Out
}

/// Render the deterministic Rust liveness table.
pub fn Rust(Plan: &Plan) -> String {
	let mut Pool: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Module: Vec<String> = Vec::new();

	let mut Compiled: Vec<String> = Vec::new();

	let mut Kind: Vec<String> = Vec::new();

	let mut Confidence: Vec<String> = Vec::new();

	let mut Disposition: Vec<String> = Vec::new();

	let mut Reason: Vec<String> = Vec::new();

	let mut Eligible_Indices: Vec<String> = Vec::new();

	for Row in &Plan.Rows {
		Module.push(Intern(&mut Pool, &mut Seen, &Row.Module).to_string());

		let Compiled_Index = Intern(&mut Pool, &mut Seen, &Row.Compiled);

		Compiled.push(Compiled_Index.to_string());

		Kind.push(Intern(&mut Pool, &mut Seen, &Row.Kind).to_string());

		Confidence
			.push(Intern(&mut Pool, &mut Seen, &Row.Confidence).to_string());

		Disposition
			.push(Intern(&mut Pool, &mut Seen, &Row.Disposition).to_string());

		Reason.push(Intern(&mut Pool, &mut Seen, &Row.Reason).to_string());

		if Row.Disposition == Candidate {
			Eligible_Indices.push(Compiled_Index.to_string());
		}
	}

	let Strings: Vec<String> =
		Pool.iter().map(|Each| format!("{:?}", Each.as_str())).collect();

	let Strings_Text = Lines(&Strings);

	let Module_Text = Lines(&Module);

	let Compiled_Text = Lines(&Compiled);

	let Kind_Text = Lines(&Kind);

	let Confidence_Text = Lines(&Confidence);

	let Disposition_Text = Lines(&Disposition);

	let Reason_Text = Lines(&Reason);

	let Eligible_Text = Lines(&Eligible_Indices);

	let Count = Plan.Rows.len().to_string();

	let Eligible_Count = Eligible_Indices.len().to_string();

	let Schema = format!("{:?}", Plan.Schema);

	let Policy = format!("{:?}", Plan.Policy);

	let GraphDigest = format!("{:?}", Plan.GraphDigest);

	let PlanDigest = format!("{:?}", Plan.Digest);

	let Candidates = Plan.Candidates.to_string();

	let Kept = Plan.Kept.to_string();

	let mut Out = String::new();

	Out.push_str(&::Generator::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("SCHEMA", Schema.as_str()),
			("POLICY", Policy.as_str()),
			("GRAPH_DIGEST", GraphDigest.as_str()),
			("PLAN_DIGEST", PlanDigest.as_str()),
			("CANDIDATES", Candidates.as_str()),
			("KEPT", Kept.as_str()),
			("STRINGS", Strings_Text.as_str()),
			("MODULE", Module_Text.as_str()),
			("COMPILED", Compiled_Text.as_str()),
			("KIND", Kind_Text.as_str()),
			("CONFIDENCE", Confidence_Text.as_str()),
			("DISPOSITION", Disposition_Text.as_str()),
			("REASON", Reason_Text.as_str()),
			("COUNT", Count.as_str()),
			("ELIGIBLE_INDICES", Eligible_Text.as_str()),
			("ELIGIBLE_COUNT", Eligible_Count.as_str()),
		],
	));

	Out
}
