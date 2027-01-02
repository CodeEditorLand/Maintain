//! # Gate::Check::State::Checks::Factory_Manifest: Round-trip a manifest with one record and require its check.
//!
//! ## Contract
//!
//! - `Fn`: Round-trip a manifest with one record and require its check.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Round-trip a manifest with one record and require its check.
pub fn Fn() -> Result<(), String> {
	let mut Manifest = Factory::Report::Manifest::ReportManifest::New();

	Manifest.Push(Factory::Report::Record::New::Fn(
		Evidential::Record::Word::Enum::RecordWord::Expanded,
		"gate",
		0,
		"Source/Gate.rs:1:1",
		"Out/Gate.rs:1:1",
		"origin",
		"in",
		"out",
	));

	let Parsed =
		Factory::Report::Manifest::ReportManifest::Parse(&Manifest.Text())?;

	match Parsed == Manifest {
		true => Parsed.Check(),

		false => Err(String::from("manifest did not round-trip")),
	}
}
