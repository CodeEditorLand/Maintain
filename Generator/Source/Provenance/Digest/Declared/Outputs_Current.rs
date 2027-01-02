//! # Provenance::Digest::Declared::Outputs_Current: whether every recorded declared output still exists with its recorded digest

/// Whether every recorded declared output still exists with its recorded
/// digest; an empty recorded list is `Missing` because it proves no output.
/// Thin view over `Hosted::Certificate::Output_State::Check` with the Maintain
/// ledger vocabulary and `Derived_Resolver`.
pub fn Fn(
	Root: &Path,

	Outputs: &[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Snapshot =
		match Outputs.iter().any(|Each| Derived_Section_Path(&Each.At)) {
			true => Open_Derived_Snapshot(Root),

			false => None,
		};

	let Resolver = Derived_Resolver::Struct::New(Root, Snapshot.as_ref());

	let Source = Hosted::Certificate::Declared::Resolver_Source::New(&Resolver);

	match Hosted::Certificate::Output_State::Check(
		Root,
		&Source,
		&Vocabulary::Struct,
		Outputs,
	) {
		Hosted::Certificate::Output_State::State::Current => {
			Hosted::Stage::Cache::Output_State::Current
		},

		Hosted::Certificate::Output_State::State::Missing => {
			Hosted::Stage::Cache::Output_State::Missing
		},

		Hosted::Certificate::Output_State::State::Changed => {
			Hosted::Stage::Cache::Output_State::Changed
		},
	}
}

use crate::Provenance::Digest::Certificate::Derived_Resolver;
use crate::Provenance::Digest::Declared::Vocabulary;
use crate::Provenance::Digest::Section::Derived_Path::Fn as Derived_Section_Path;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
