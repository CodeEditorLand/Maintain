//! # CLI::Run::Inspect::Parser::Invocation: Parse an invocation file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Invocation` verb: Parse an invocation file,
//!   check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse an invocation file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> ErrorResultType<()> {

	crate::CLI::Run::Contract::ShowRecord::Fn(
		&Path,

		"invocation",

		Operational::Activation::Invocation::Parse::Fn,

		|Each| Operational::Activation::Invocation::Check::Fn(Each),

		|Each| Operational::Activation::Invocation::Digest::Fn(Each),
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
