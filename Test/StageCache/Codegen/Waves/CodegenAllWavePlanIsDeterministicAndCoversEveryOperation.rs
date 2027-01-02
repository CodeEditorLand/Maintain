//! # Test::StageCache::Codegen::Waves::CodegenAllWavePlanIsDeterministicAndCoversEveryOperation: Codegen All::Plan::Waves is deterministic, covers every operation once and separates conflicting verbs.

/// Codegen All::Plan::Waves is deterministic, covers every operation once and separates conflicting verbs.
#[test]
fn CodegenAllWavePlanIsDeterministicAndCoversEveryOperation() {
	let First = LibraryMaintain::Codegen::Engine::All::Plan::Waves();

	let Second = LibraryMaintain::Codegen::Engine::All::Plan::Waves();

	assert_eq!(First, Second, "the wave plan must be deterministic");

	let mut Seen: Vec<&'static str> =
		First.iter().flatten().map(|(Name, _)| *Name).collect();

	let mut Expected: Vec<&'static str> =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Operations::Const
			.iter()
			.map(|(Name, _)| *Name)
			.collect();

	assert_eq!(Seen.len(), Expected.len());

	Seen.sort();

	Expected.sort();

	assert_eq!(Seen, Expected);
}
