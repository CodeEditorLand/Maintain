//! # Gate::Check::Contract::Connective_Round_Trip: Round-trip a folded graph through text, validate it, and check closure,
//!
//! ## Contract
//!
//! - `Fn`: Round-trip a folded graph through text, validate it, and check
//!   closure,
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip a folded graph through text, validate it, and check closure,
/// subgraph and merge.
pub fn Fn() -> Result<(), String> {
	let Assembly = Compositional::Graph::Vocabulary::Node::VocabularyNode::Assembly(
		"Gate".to_string(),
	);

	let Material = Compositional::Graph::Vocabulary::Node::VocabularyNode::Material(
		"Check".to_string(),
	);

	let Graph = Graph_Type::Fold(
		vec![Assembly.clone(), Material.clone()],
		vec![Compositional::Graph::Structure::Connection::StructureConnection::New(
			Assembly.clone(),
			Compositional::Graph::Vocabulary::Edge::VocabularyEdge::Uses,
			Material.clone(),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	let Parsed = Graph_Type::Parse(&Graph.Text()).map_err(|Why| Why.Text())?;

	M!(Guard(
		Parsed.Check_Digest(),
		String::from("parsed graph digest does not match")
	));

	if Graph.Closure(&Assembly).len() != 2 {
		return Err(String::from("closure missed a node"));
	}

	if Graph
		.Subgraph(&[Assembly.clone()])
		.map_err(|Why| Why.Text())?
		.Nodes
		.len()
		!= 1
	{
		return Err(String::from("subgraph kept the wrong nodes"));
	}

	let Merged = Graph.Merge(&Graph).map_err(|Why| Why.Text())?;

	match Merged.Nodes.len() == 2 {
		true => Ok(()),

		false => Err(String::from("merge changed the node count")),
	}
}

use Compositional::Graph::Structure::Connective::StructureConnective as Graph_Type;

use ::MaintainDeclaration::Assembly;
