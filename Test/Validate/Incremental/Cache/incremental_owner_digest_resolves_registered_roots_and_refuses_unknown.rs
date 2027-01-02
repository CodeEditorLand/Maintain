//! # Test::Validate::Incremental::Cache::incremental_owner_digest_resolves_registered_roots_and_refuses_unknown: Incremental owner digest resolves registered roots and refuses unknown.

/// Incremental owner digest resolves registered roots and refuses unknown.
#[test]
fn incremental_owner_digest_resolves_registered_roots_and_refuses_unknown() {
	let Owner = [::GeneratorRegistry::Input::Declare_Owner::Fn("Exchange")];

	let Digest =
		Incremental::Owner_Digest(&Root(), &Owner).expect("owner digest");

	assert_eq!(Digest.len(), 64);

	let Unknown = [::GeneratorRegistry::Input::Declare_Owner::Fn("Missing")];

	assert!(Incremental::Owner_Digest(&Root(), &Unknown).is_err());

	let Symbolic = [::GeneratorRegistry::Input::Declare_File::Fn("SOME_SYMBOLIC_VALUE")];

	assert!(
		Incremental::Identity(
			&Root(),
			Incremental::Stage_Gate,
			"SymbolicCheck",
			&Symbolic,
			CACHE_CONFIG,
		)
		.is_err()
	);
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::{
	Core::Root::Fn as Root,
	Incremental::Cache_Configuration::Const as CACHE_CONFIG,
};
