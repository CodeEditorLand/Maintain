//! # Gate::Check::State::Connective_Fold: Fold two nodes with one edge, validate, and require a matching digest.
//!
//! ## Contract
//!
//! - `Fn`: Fold two nodes with one edge, validate, and require a matching
//!   digest.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Fold two nodes with one edge, validate, and require a matching digest.
pub fn Fn() -> Result<(), String> {
	let Graph = Graph_Type::Fold(
		vec![
			Compositional::Graph::Vocabulary::Node::VocabularyNode::Assembly(
				"Gate".to_string(),
			),
			Compositional::Graph::Vocabulary::Node::VocabularyNode::Material(
				"Check".to_string(),
			),
		],
		vec![Compositional::Graph::Structure::Connection::StructureConnection::New(
			Compositional::Graph::Vocabulary::Node::VocabularyNode::Assembly(
				"Gate".to_string(),
			),
			Compositional::Graph::Vocabulary::Edge::VocabularyEdge::Uses,
			Compositional::Graph::Vocabulary::Node::VocabularyNode::Material(
				"Check".to_string(),
			),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	match Graph.Check_Digest() {
		true => Ok(()),

		false => {
			Err(String::from("folded graph digest does not match its text"))
		},
	}
}

use Compositional::Graph::Structure::Connective::StructureConnective as Graph_Type;

use ::MaintainDeclaration::Assembly;
