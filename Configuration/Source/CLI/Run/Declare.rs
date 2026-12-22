//! # CLI::Run::Declare: Parse authored Error declarations and print their codes.
//!
//! ## Contract
//!
//! - `Fn(<Path>, <All>) -> Type<()>`: the `Declare` verb: Parse authored Error
//!   declarations and print their codes.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Parse authored Error declarations and print their codes.
pub fn Fn(Path:std::path::PathBuf, All:bool) -> Type<()> {

	let Text = super::Read_File(&Path)?;

	if All {
		let Rows = Factory::Declaration::All(&Text)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

		crate::Runtime::Report::Line(
			Evidential::Word::Kind,

			&["Declarations", &Rows.len().to_string()],
		);

		for Each in &Rows {
			crate::Runtime::Report::Line(
				Evidential::Word::Note,

				&[&Each.Kind, &Each.Name, &Each.Field.len().to_string()],
			);
		}

		return Ok(());
	}

	let Errors = Factory::Declaration::Errors(&Text)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line(
		Evidential::Word::Kind,

		&["Errors", &Errors.len().to_string()],
	);

	for Each in &Errors {
		crate::Runtime::Report::Line(
			Evidential::Word::Note,

			&[&Each.Name, &Each.Code, &Each.Message],
		);
	}

	Ok(())
}
