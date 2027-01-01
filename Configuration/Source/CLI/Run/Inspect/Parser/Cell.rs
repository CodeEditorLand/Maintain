//! # CLI::Run::Inspect::Parser::Cell: Parse a cell file, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Cell` verb: Parse a cell file, check it and
//!   print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse a cell file, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> ErrorResultType<()> {

	crate::CLI::Run::Contract::ShowRecord::Fn(
		&Path,

		"cell",

		Compositional::Graph::Structure::Cell::Parse::Fn,

		|Each| Compositional::Graph::Structure::Cell::Check::Fn(Each),

		|Each| Compositional::Graph::Structure::Cell::Digest::Fn(Each),
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
