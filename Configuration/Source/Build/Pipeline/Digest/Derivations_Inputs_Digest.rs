//! # Build::Pipeline::Digest::Derivations_Inputs_Digest: digest the derivations
//! stage semantic inputs

pub(crate) fn Fn(Root: &Path) -> String {
	let mut Parts: Vec<String> =
		vec![String::from("land.build-pipeline-derivations/1")];

	for Entry in crate::Derivation::Catalog::All() {
		if !Derivation_Selected(&Entry) {
			continue;
		}

		let Input = ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
			Root,
			Entry.Ledger.Inputs,
		);

		Parts.push(format!("{}@{}\t{}", Entry.ID, Entry.Version, Input));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Digest::Parts::Fn(&Refs)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::Derivation_Selected::Fn as Derivation_Selected,
};
