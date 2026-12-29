//! # CLI::Run::Workspace::Dev: Print the records captured by the development telemetry ring.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Dev` verb: Print the records captured by the
//!   development telemetry ring.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print the records captured by the development telemetry ring.
pub fn Fn() -> Type<()> {
	for Each in Pulse::Capture::Drain::Fn() {
		let Field:Vec<&str> = Each.Field.iter().map(String::as_str).collect();

		println!("{}", Evidential::Record::Text::Fn(Each.Word, &Field));
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
