//! # CLI::Run::Inspect::Report::Catalogue: Print every Division/Operation address in the Composite catalogue.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Catalogue` verb: Print every Division/Operation
//!   address in the Composite catalogue.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print every Division/Operation address in the Composite catalogue.
pub fn Fn() -> Type<()> {
	Composite::Vocabulary::Catalogue::Validate::Fn()
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	let Addresses =
		Composite::Vocabulary::Catalogue::Lookup::All_Addresses::Fn();

	crate::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::Enum::Kind,
		&[
			"Catalogue",
			&Composite::Vocabulary::Catalogue::Lookup::Count::Fn().to_string(),
		],
	);

	for Each in Composite::Vocabulary::Catalogue::Division::Enum::All() {
		crate::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::Enum::Note,
			&[Each.Number(), Each.Name(), &Each.Operations().len().to_string()],
		);
	}

	for Each in &Addresses {
		crate::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::Enum::Note,
			&[Each],
		);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
