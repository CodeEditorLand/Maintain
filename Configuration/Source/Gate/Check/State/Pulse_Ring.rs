//! # Gate::Check::State::Pulse_Ring: Push three entries into a two-slot ring and require bound and drop count.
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

	let mut Ring = Pulse::Capture::Ring::Struct::New(2);

	Ring.Push(Evidential::Record::Word::Enum::Enum::Note, &["one"]);

	Ring.Push(Evidential::Record::Word::Enum::Enum::Note, &["two"]);

	Ring.Push(Evidential::Record::Word::Enum::Enum::Note, &["three"]);

	match Ring.Len() == 2 && Ring.Dropped_Count() == 1 {
		true => Ok(()),

		false => Err(String::from("dev ring did not bound its entries")),
	}
}
