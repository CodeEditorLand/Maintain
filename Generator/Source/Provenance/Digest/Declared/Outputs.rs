//! # Provenance::Digest::Declared::Outputs: recorded stage outputs of a declared output list

/// The recorded stage outputs of a declared output list: one `Output` row per
/// declared output in declaration order. A missing declared output is kept
/// with an empty digest so a partial or absent regeneration is recorded as
/// missing and the next probe returns `Output_Missing` instead of omitting
/// the declaration.
pub fn Fn(
	Root: &Path,

	Declared: &[&str],
) -> Vec<Hosted::Stage::Cache::Output> {
	let Snapshot = match Declared.iter().any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	Declared
		.iter()
		.map(|Each| {
			let Row = Output_With(Root, Each, Snapshot.as_ref());

			Hosted::Stage::Cache::Output {
				At: (*Each).to_string(),

				Digest: match Row.Kind.as_str() {
					"Missing" => String::new(),

					_ => Row.SHA256,
				},
			}
		})
		.collect()
}

use crate::Provenance::Digest::Declared::Output_With::Fn as Output_With;
use crate::Provenance::Digest::Section::Derived_Path::Fn as Derived_Section_Path;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
