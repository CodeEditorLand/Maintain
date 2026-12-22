//! # CLI::Run::Dev: Print the records captured by the development telemetry ring.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Dev` verb: Print the records captured by the
//!   development telemetry ring.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Print the records captured by the development telemetry ring.
pub fn Fn() -> Type<()> {

	for Each in Pulse::Drained() {
		let Field:Vec<&str> = Each.Field.iter().map(String::as_str).collect();

		println!("{}", Evidential::Text(Each.Word, &Field));
	}

	Ok(())
}
