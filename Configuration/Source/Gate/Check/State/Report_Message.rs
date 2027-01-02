//! # Gate::Check::State::Checks::Report_Message: Validate a message text, code and id.
//!
//! ## Contract
//!
//! - `Fn`: Validate a message text, code and id.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Validate a message text, code and id.
pub fn Fn() -> Result<(), String> {
	Evidential::Message::Check::Fn("gate message is a single line")?;

	Evidential::Message::Code::Fn("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID::Fn("gate-pass")
}
