//! # CLI::Run::Material: Parse a material file, check it and print its address.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Material` verb: Parse a material file,
//!   check it and print its address.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse a material file, check it and print its address.
pub fn Fn(Path:std::path::PathBuf) -> Type<()> {

	let Text = super::Read_File(&Path)?;

	let Parsed = Composite::Material::Parse(&Text).ok_or_else(|| {
		crate::Runtime::Error::Enum::Refused(
			"material text did not parse".to_string(),
		)
	})?;

	Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

	let Address = M!(Parsed.Address() |> Default);

	crate::Runtime::Report::Line(
		Evidential::Word::Done,

		&[&Path.display().to_string(), &Address],
	);

	Ok(())
}
