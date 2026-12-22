//! # CLI::Run::ReceiptFile: Parse an activation receipt file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `ReceiptFile` verb: Parse an activation
//!   receipt file, check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse an activation receipt file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	super::Show_Record(
		&Path,

		"receipt",

		Operational::Activation::Receipt::Parse,

		|Each| Each.Check(),

		|Each| Each.Digest(),
	)
}
