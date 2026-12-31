//! # CLI::Run::Inspect::Parser::Activation: Parse an activation file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Activation` verb: Parse an activation file,
//!   check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse an activation file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> ErrorResultType<()> {
	crate::CLI::Run::Contract::ShowRecord::Fn(
		&Path,
		"activation",
		Operational::Activation::Activation::ActivationActivation::Parse,
		|Each| Each.Check(),
		|Each| Each.Digest(),
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
