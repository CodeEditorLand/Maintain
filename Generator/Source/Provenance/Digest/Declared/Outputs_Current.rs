//! # Provenance::Digest::Declared::Outputs_Current: whether every recorded declared output still exists with its recorded digest

/// Whether every recorded declared output still exists with its recorded
/// digest; an empty recorded list is `Missing` because it proves no output.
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

	let mut State = Hosted::Stage::Cache::Output_State::Current;

	for Each in Outputs {
		let Row = Output_With(Root, &Each.At, Snapshot.as_ref());

		if Row.Kind == "Missing" {
			return Hosted::Stage::Cache::Output_State::Missing;
		}

		if Row.SHA256 != Each.Digest {
			State = Hosted::Stage::Cache::Output_State::Changed;
		}
	}

	State
}

use crate::Provenance::Digest::Declared::Output_With::Fn as Output_With;
use crate::Provenance::Digest::Section::Derived_Path::Fn as Derived_Section_Path;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
