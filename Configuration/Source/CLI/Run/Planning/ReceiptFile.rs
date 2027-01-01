//! # CLI::Run::Planning::ReceiptFile: Parse an activation receipt file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `ReceiptFile` verb: Parse an activation
//!   receipt file, check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse an activation receipt file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> ErrorResultType<()> {

	crate::CLI::Run::Contract::ShowRecord::Fn(
		&Path,

		"receipt",

		Operational::Activation::Receipt::Parse::Fn,

		|Each| Operational::Activation::Receipt::Check::Fn(Each),

		|Each| Operational::Activation::Receipt::Digest::Fn(Each),
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
