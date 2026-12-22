//! # CLI::Run::Invocation: Parse an invocation file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Invocation` verb: Parse an invocation file,
//!   check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse an invocation file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	super::Show_Record(
		&Path,

		"invocation",

		Operational::Activation::Invocation::Parse,

		|Each| Each.Check(),

		|Each| Each.Digest(),
	)
}
