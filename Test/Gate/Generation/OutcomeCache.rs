//! # Test::Gate::Generation::OutcomeCache: per-file Gate outcome cache matrix
//!
//! ## Contract
//!
//! - `FileBasedChecksMarkSafeCacheableWithCompleteInputs`: FixtureEnvironment,
//!   GenerationCollisionCheck, GenerationRegistryCheck and
//!   KnowledgeDCEServicesCheck are cacheable with complete input declarations,
//!   while TemplateCheck and ProfileMatrixCheck keep their own complete-digest
//!   outcome cache instead of the declared-input slot.
//! - `MUST` use temporary roots, serialize every test and environment mutation
//!   through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - Reads the real gate check table; it does not run the full live-tree Gate.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[test]
fn FileBasedChecksMarkSafeCacheableWithCompleteInputs() {
	use LibraryMaintain::Gate::Checks;

	for Name in [
		"FixtureEnvironment",
		"GenerationCollisionCheck",
		"GenerationRegistryCheck",
		"KnowledgeDCEServicesCheck",
	] {
		let Row = Checks::Find(Name).expect("gate check row");

		assert!(Row.Cache, "{Name} must be cacheable");

		assert!(
			!Checks::Inputs(Name).is_empty(),
			"{Name} must declare complete inputs"
		);
	}

	let Services = Checks::Inputs("KnowledgeDCEServicesCheck");

	assert!(Services.iter().any(|Each| {
		Each.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Digest
			&& Each.Value == "Target/Knowledge.redb#Contract.Service"
	}));

	for Name in ["TemplateCheck", "ProfileMatrixCheck"] {
		assert!(
			!Checks::Find(Name).expect("gate check row").Cache,
			"{Name} keeps its own complete-digest outcome cache instead of the declared-input slot"
		);
	}
}
