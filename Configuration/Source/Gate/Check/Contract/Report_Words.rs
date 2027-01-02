//! # Gate::Check::Contract::RoundTrip::Report_Words: Round-trip every `Evidential::Record::Word::Enum::Enum` and validate message text, code and id.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip every `Evidential::Record::Word::Enum::Enum` and validate
//!   message text, code and id.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip every `Evidential::Record::Word::Enum::Enum` and validate message
/// text, code and id.
pub fn Fn() -> Result<(), String> {
	for Each in Evidential::Record::Word::Enum::RecordWord::All() {
		if Evidential::Record::Word::Enum::RecordWord::Parse(Each.Name())
			!= Some(Each)
		{
			return Err(format!("word `{}` did not round-trip", Each.Name()));
		}
	}

	Evidential::Message::Check::Fn("gate message is a single line")?;

	Evidential::Message::Code::Fn("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID::Fn("gate-pass")
}
