//! # Build::Pipeline::Digest::Ledger_Inputs_Digest: digest one derivation
//! ledger's declared inputs

pub(crate) fn Fn(Root: &Path, ID: &str, Fallback: &[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Row.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root, Row.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, Fallback)
}

use std::path::Path;
