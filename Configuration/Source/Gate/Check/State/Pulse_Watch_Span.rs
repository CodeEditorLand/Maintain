//! # Gate::Check::State::Pulse::Pulse_Watch_Span: Check span row arithmetic and a `Pulse::Record::Watch` row match.
//!
//! ## Contract
//!
//! - `Fn`: Check span row arithmetic and a `Pulse::Record::Watch` row match.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Check span arithmetic and a `Pulse::Record::Watch` row match.
pub fn Fn() -> Result<(), String> {
	let One = Pulse::Span::New::Fn("gate", 1, 5);

	let Two = Pulse::Span::New::Fn("gate2", 4, 8);

	M!(Guard(
		Pulse::Span::Live::Fn(&One)
			&& Pulse::Span::Ticks::Fn(&One) == 4
			&& Pulse::Span::Overlaps::Fn(&One, &Two),
		String::from("span arithmetic is wrong")
	));

	let Entry = Evidential::Record::Row::New(
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["gate"],
	);

	let Watch = Pulse::Record::Watch::New(
		Some(Evidential::Record::Word::Enum::RecordWord::Note),
		Some("gat".to_string()),
	);

	match Pulse::Record::Watch::Matches::Fn(&Watch, &Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}
