//! # CLI::Run::Inspect::Report::Declare: Parse authored Error declarations and print their codes.
//!
//! ## Contract
//!
//! - `Fn(<Path>, <All>) -> Type<()>`: the `Declare` verb: Parse authored Error
//!   declarations and print their codes.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse authored Error declarations and print their codes.
pub fn Fn(Path: std::path::PathBuf, All: bool) -> ErrorResultType<()> {
	let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

	if All {
		let Rows = Factory::Declaration::All::Fn(&Text)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::RecordWord::Kind,
			&["Declarations", &Rows.len().to_string()],
		);

		for Each in &Rows {
			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Note,
				&[
					&Each.Body.Kind,
					&Each.Body.Name,
					&Each.Body.Field.len().to_string(),
				],
			);
		}

		return Ok(());
	}

	let Errors = Factory::Declaration::Errors::Fn(&Text)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Kind,
		&["Errors", &Errors.len().to_string()],
	);

	for Each in &Errors {
		::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::RecordWord::Note,
			&[&Each.Name, &Each.Code, &Each.Message],
		);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
