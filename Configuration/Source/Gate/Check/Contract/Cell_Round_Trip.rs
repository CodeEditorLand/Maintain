//! # Gate::Check::Contract::Cell_Round_Trip: Round-trip a cell through text and require equal value and digest.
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
	let Cell = Compositional::Graph::Structure::Cell::StructureCell::New(
		"gate".to_string(),
		vec![Compositional::Graph::Structure::Port::StructurePort::New(
			"in",
			Compositional::Graph::Vocabulary::Port_Direction::VocabularyPort_Direction::In,
			Compositional::Graph::Vocabulary::Port_Kind::VocabularyPort_Kind::Token,
		)],
		vec![Compositional::Graph::Structure::Attribute::StructureAttribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	Cell.Check()?;

	let Parsed =
		Compositional::Graph::Structure::Cell::StructureCell::Parse(&Cell.Text())
			.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}
