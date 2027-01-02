//! # Gate::Check::Contract::RoundTrip::Connective_Round_Trip: round-trip a folded graph through text, validate it, and check closure, subgraph and merge
//!
//! ## Contract
//!
//! - `Fn`: round-trip a folded graph through text, validate it, and check
//!   closure, subgraph and merge.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip a folded graph through text, validate it, and check closure,
/// subgraph and merge.
pub fn Fn() -> Result<(), String> {
	let Assembly = Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
		"assembly", "Gate",
	)
	.expect("assembly node kind");

	let Material = Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
		"material", "Check",
	)
	.expect("material node kind");

	let Graph = Graph_Type::Fold::Fn(
		vec![Assembly.clone(), Material.clone()],
		vec![Compositional::Graph::Structure::Connection::New::Fn(
			Assembly.clone(),
			Compositional::Graph::Vocabulary::Edge::VocabularyEdge::Uses,
			Material.clone(),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph_Type::Validate::Fn(&Graph)?;

	let Text = Graph_Type::Text::Fn(&Graph);

	let Parsed = Graph_Type::Parse::Fn(&Text).map_err(|Why| Why.Text())?;

	M!(Guard(
		Graph_Type::Check_Digest::Fn(&Parsed),
		String::from("parsed graph digest does not match")
	));

	if Graph_Type::Closure::Fn(&Graph, &Assembly).len() != 2 {
		return Err(String::from("closure missed a node"));
	}

	if Graph_Type::Subgraph::Fn(&Graph, &[Assembly.clone()])
		.map_err(|Why| Why.Text())?
		.Body
		.Nodes
		.len()
		!= 1
	{
		return Err(String::from("subgraph kept the wrong nodes"));
	}

	let Merged =
		Graph_Type::Merge::Fn(&Graph, &Graph).map_err(|Why| Why.Text())?;

	match Merged.Body.Nodes.len() == 2 {
		true => Ok(()),

		false => Err(String::from("merge changed the node count")),
	}
}

use Compositional::Graph::Structure::Connective as Graph_Type;
