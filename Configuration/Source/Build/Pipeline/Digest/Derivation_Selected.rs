//! # Build::Pipeline::Digest::Derivation_Selected: test whether a derivation
//! belongs to a stage

pub(crate) fn Fn(Entry: &crate::Derivation::Catalog::Entry) -> bool {
	Entry.Ledger.Policy != "BuildOnly"
		|| Entry
			.Ledger
			.Outputs
			.iter()
			.any(|Output| Output.starts_with("Target/Knowledge.redb#"))
}
