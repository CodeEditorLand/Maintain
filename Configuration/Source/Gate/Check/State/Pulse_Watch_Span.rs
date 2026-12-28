//! # Gate::Check::State::Pulse_Watch_Span: Check span arithmetic and a `Pulse::Record::Watch::Struct` match.
//!
//! ## Contract
//!
//! - `Fn`: Check span arithmetic and a `Pulse::Record::Watch::Struct` match.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Check span arithmetic and a `Pulse::Record::Watch::Struct` match.
pub fn Fn() -> Result<(), String> {

	let One = Pulse::Span::Struct::New("gate", 1, 5);

	let Two = Pulse::Span::Struct::New("gate2", 4, 8);

	M!(Guard(
		One.Live() && One.Ticks() == 4 && One.Overlaps(&Two),

		String::from("span arithmetic is wrong")
	));

	let Entry = Pulse::Record::Entry::Struct::New(
		Evidential::Record::Word::Enum::Enum::Note,

		&["gate"],
	);

	let Watch = Pulse::Record::Watch::Struct {
		Contains:Some("gat".to_string()),

		Word:Some(Evidential::Record::Word::Enum::Enum::Note),
	};

	match Watch.Matches(&Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}
