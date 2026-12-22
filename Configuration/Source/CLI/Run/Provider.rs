//! # CLI::Run::Provider: Parse a provider file, check its qualification and print its operation.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Provider` verb: Parse a provider file,
//!   check its qualification and print its operation.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse a provider file, check its qualification and print its operation.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	let Text = super::Read_File(&Path)?;

	let Parsed = Composite::Provider::Parse(&Text).ok_or_else(|| {
		crate::Runtime::Error::Enum::Refused(
			"provider text did not parse".to_string(),
		)
	})?;

	Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line(
		Evidential::Word::Done,

		&[&Path.display().to_string(), &Parsed.Name, &Parsed.Operation],
	);

	Ok(())
}
