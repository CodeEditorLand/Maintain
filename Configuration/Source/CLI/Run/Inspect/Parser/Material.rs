//! # CLI::Run::Inspect::Parser::Material: Parse a material file, check it and print its address.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Material` verb: Parse a material file,
//!   check it and print its address.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse a material file, check it and print its address.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {
	let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

	let Parsed = Composite::Material::Material::Struct::Parse(&Text)
		.ok_or_else(|| {
			::Generator::Runtime::Error::Enum::Refused(
				"material text did not parse".to_string(),
			)
		})?;

	Parsed.Check().map_err(::Generator::Runtime::Error::Enum::Refused)?;

	let Address = M!(Parsed.Address() |> Default);

	crate::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::Enum::Done,
		&[&Path.display().to_string(), &Address],
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
