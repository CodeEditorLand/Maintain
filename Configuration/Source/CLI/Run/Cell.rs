//! # CLI::Run::Cell: Parse a cell file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Cell` verb: Parse a cell file, check it and
//!   print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse a cell file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	super::Show_Record(
		&Path,

		"cell",

		Compositional::Graph::Cell::Parse,

		|Each| Each.Check(),

		|Each| Each.Digest(),
	)
}
