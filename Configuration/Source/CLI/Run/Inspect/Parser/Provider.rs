//! # CLI::Run::Inspect::Parser::Provider: Parse a provider file, check its qualification and print its operation.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Provider` verb: Parse a provider file,
//!   check its qualification and print its operation.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse a provider file, check its qualification and print its operation.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {
	let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

	let Parsed = Composite::Material::Provider::Provider::Struct::Parse(&Text)
		.ok_or_else(|| {
			::Generator::Runtime::Error::Enum::Refused(
				"provider text did not parse".to_string(),
			)
		})?;

	Parsed.Check().map_err(::Generator::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::Enum::Done,
		&[&Path.display().to_string(), &Parsed.Name, &Parsed.Operation],
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
