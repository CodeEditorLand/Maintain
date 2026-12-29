//! # CLI::Run::Inspect::Parser::Manifest: Read a Factory expansion manifest, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Manifest` verb: Read a Factory expansion
//!   manifest, check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Read a Factory expansion manifest, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {
	let Parsed = Factory::Report::Manifest::Struct::Read(&Path)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	Parsed.Check().map_err(::Generator::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::Enum::Kind,
		&["Manifest", &Parsed.Len().to_string(), &Parsed.Digest()],
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
