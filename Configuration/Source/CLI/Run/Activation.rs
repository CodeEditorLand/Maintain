//! # CLI::Run::Activation: Parse an activation file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Activation` verb: Parse an activation file,
//!   check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse an activation file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	super::Show_Record(
		&Path,

		"activation",

		Operational::Activation::Activation::Parse,

		|Each| Each.Check(),

		|Each| Each.Digest(),
	)
}
