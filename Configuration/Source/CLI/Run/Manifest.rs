//! # CLI::Run::Manifest: Read a Factory expansion manifest, check it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Manifest` verb: Read a Factory expansion
//!   manifest, check it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Read a Factory expansion manifest, check it and print its digest.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	let Parsed = Factory::Report::Manifest::Read(&Path)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line(
		Evidential::Word::Kind,

		&["Manifest", &Parsed.Len().to_string(), &Parsed.Digest()],
	);

	Ok(())
}
