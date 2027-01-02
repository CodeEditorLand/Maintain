//! # Gate::Check::State::Checks::Connective_Fold: Fold two nodes with one edge, validate, and require a matching digest.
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
	let Graph = Graph_Type::Fold::Fn(
		vec![
			Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"assembly", "Gate",
			)
			.expect("assembly node kind"),
			Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"material", "Check",
			)
			.expect("material node kind"),
		],
		vec![Compositional::Graph::Structure::Connection::New::Fn(
			Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"assembly", "Gate",
			)
			.expect("assembly node kind"),
			Compositional::Graph::Vocabulary::Edge::VocabularyEdge::Uses,
			Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"material", "Check",
			)
			.expect("material node kind"),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph_Type::Validate::Fn(&Graph)?;

	match Graph_Type::Check_Digest::Fn(&Graph) {
		true => Ok(()),

		false => {
			Err(String::from("folded graph digest does not match its text"))
		},
	}
}

use Compositional::Graph::Structure::Connective as Graph_Type;
