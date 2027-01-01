//! # CLI::Run::Contract::ShowRecord: read, parse, check and report one text record
//!
//! ## Contract
//!
//! - `Fn<Item>(Path, What, Parse, Check, Digest) -> Type<()>`: read, parse,
//!   check and report one text record with its digest.
//! - `MUST` refuse a record whose text does not parse or whose check fails
//!   (mechanism: `Generator::Runtime::Error::Enum::Refused`).

/// Read, parse, check and report one text record with its digest.
pub(in crate::CLI::Run) fn Fn<Item>(
	Path: &std::path::Path,

	What: &str,

	Parse: impl Fn(&str) -> Option<Item>,

	Check: impl Fn(&Item) -> Result<(), String>,

	Digest: impl Fn(&Item) -> String,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<()> {
	let Text = super::ReadFile::Fn(Path)?;

	let Parsed = Parse(&Text).ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"{What} text did not parse"
		))
	})?;

	Check(&Parsed)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Done,
		&[&Path.display().to_string(), &Digest(&Parsed)],
	);

	Ok(())
}
