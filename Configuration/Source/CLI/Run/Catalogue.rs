//! # CLI::Run::Catalogue: Print every Division/Operation address in the Composite catalogue.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Catalogue` verb: Print every Division/Operation
//!   address in the Composite catalogue.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Print every Division/Operation address in the Composite catalogue.
pub fn Fn() -> Type<()> {

	Composite::Catalogue::Validate()
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Addresses = Composite::Catalogue::All_Addresses();

	crate::Runtime::Report::Line(
		Evidential::Word::Kind,

		&["Catalogue", &Composite::Catalogue::Count().to_string()],
	);

	for Each in Composite::Catalogue::Division::All() {
		crate::Runtime::Report::Line(
			Evidential::Word::Note,

			&[Each.Number(), Each.Name(), &Each.Operations().len().to_string()],
		);
	}

	for Each in &Addresses {
		crate::Runtime::Report::Line(Evidential::Word::Note, &[Each]);
	}

	Ok(())
}
