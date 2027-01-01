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
pub fn Fn() -> ErrorResultType<()> {
	for Each in Pulse::Capture::Drain::Fn() {
		let Field: Vec<&str> =
			Each.Body.Fields.iter().map(String::as_str).collect();

		println!("{}", Evidential::Record::Text::Fn(Each.Body.Word, &Field));
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
