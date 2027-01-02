//! # Provenance::Digest::Declared::Inputs_Digest: SHA-256 over the declared input rows in declaration order

/// SHA-256 over the declared input rows in declaration order, including
/// symbolic declarations (which carry no digest but still identify the
/// generator's input contract), folded through `Hosted::Digest::Parts`.
///
/// This is the input identity a stage cache records for a generator or
/// derivation whose inputs are declared in the typed registry ledger.
pub fn Fn(Root: &Path, Declared: &[&str]) -> String {
	let Snapshot = match Declared.iter().any(|Each| Derived_Section_Path(Each))
	{
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let Parts: Vec<String> = Declared
		.iter()
		.map(|Each| {
			let Row = Input_With(Root, Each, Snapshot.as_ref());

			format!("{}\t{}\t{}\t{}", Row.Path, Row.Kind, Row.SHA256, Row.Bytes)
		})
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Digest::Parts::Fn(&Refs)
}

use crate::Provenance::Digest::Declared::Input_With::Fn as Input_With;
use crate::Provenance::Digest::Section::Derived_Path::Fn as Derived_Section_Path;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
