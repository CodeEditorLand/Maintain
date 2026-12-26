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

	let Cell = Compositional::Graph::Structure::Cell::Struct::New(
		"gate".to_string(),

		vec![Compositional::Graph::Structure::Port::Struct::New(
			"in",

			Compositional::Graph::Vocabulary::Port_Direction::Enum::In,

			Compositional::Graph::Vocabulary::Port_Kind::Enum::Token,
		)],

		vec![Compositional::Graph::Structure::Attribute::Struct::New("k", "v")],

		String::new(),

		String::new(),
	);

	Cell.Check()?;

	let Parsed =
		Compositional::Graph::Structure::Cell::Struct::Parse(&Cell.Text())
			.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}
