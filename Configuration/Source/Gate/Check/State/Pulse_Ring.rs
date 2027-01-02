//! # Gate::Check::State::Pulse::Pulse_Ring: Push three entries into a two-slot ring and require bound and drop count.
//!
//! ## Contract
//!
//! - `Fn`: Push three entries into a two-slot ring and require bound and drop
//!   count.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Push three entries into a two-slot ring and require bound and drop count.
pub fn Fn() -> Result<(), String> {
	let mut Ring = Pulse::Capture::Ring::New::Fn(2);

	Pulse::Capture::Ring::Push::Fn(
		&mut Ring,
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["one"],
	);

	Pulse::Capture::Ring::Push::Fn(
		&mut Ring,
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["two"],
	);

	Pulse::Capture::Ring::Push::Fn(
		&mut Ring,
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["three"],
	);

	match Pulse::Capture::Ring::Len::Fn(&Ring) == 2
		&& Pulse::Capture::Ring::Dropped_Count::Fn(&Ring) == 1
	{
		true => Ok(()),

		false => Err(String::from("dev ring did not bound its entries")),
	}
}
