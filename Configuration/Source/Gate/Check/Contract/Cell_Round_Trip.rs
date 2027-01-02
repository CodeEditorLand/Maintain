//! # Gate::Check::Contract::RoundTrip::Cell_Round_Trip: Round-trip a cell through text and require equal value and digest.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip a cell through text and require equal value and digest.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip a cell through text and require equal value and digest.
pub fn Fn() -> Result<(), String> {
	let Cell = Compositional::Graph::Structure::Cell::New::Fn(
		"gate".to_string(),

		vec![Compositional::Graph::Structure::Port::New::Fn(
			"in",

			Compositional::Graph::Vocabulary::Port_Direction::VocabularyPort_Direction::In,

			Compositional::Graph::Vocabulary::Port_Kind::VocabularyPort_Kind::Token,
		)],

		vec![Compositional::Graph::Structure::Attribute::New::Fn("k", "v")],

		String::new(),

		String::new(),
	);

	Compositional::Graph::Structure::Cell::Check::Fn(&Cell)?;

	let Text = Compositional::Graph::Structure::Cell::Text::Fn(&Cell);

	let Parsed = Compositional::Graph::Structure::Cell::Parse::Fn(&Text)
		.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell
		&& Compositional::Graph::Structure::Cell::Digest::Fn(&Parsed)
			== Compositional::Graph::Structure::Cell::Digest::Fn(&Cell)
	{
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}
