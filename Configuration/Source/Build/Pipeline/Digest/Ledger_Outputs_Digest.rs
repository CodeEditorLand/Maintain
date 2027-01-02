//! # Build::Pipeline::Digest::Ledger_Outputs_Digest: digest a stage's declared
//! and generated outputs

pub(crate) fn Fn(Root: &Path, ID: &str, Fallback: &[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Row.ID == ID {
			return Declared_Output_State(Root, Row.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	Declared_Output_State(Root, Fallback)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::Declared_Output_State::Fn as Declared_Output_State,
};
