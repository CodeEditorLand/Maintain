//! # Test::Validate::Incremental::Cache::incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change: Incremental outcome cache invalidates on owner generator and configuration change.

/// Incremental outcome cache invalidates on owner generator and configuration change.
#[test]
fn incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change()

 {

	let Fixture = Scratch("incremental-cache-identity");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Base = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-digest",

		"configuration-digest",
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Base,

		Incremental::Stage_Gate,

		"OwnerSample",
	));

	let Owner_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-changed",

		"generator-digest",

		"configuration-digest",
	)
	.expect("identity");

	let Owner_Miss = Incremental::Probe(
		&Fixture,

		&Owner_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Owner_Miss.Is_Hit());

	assert_eq!(Owner_Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let Generator_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-changed",

		"configuration-digest",
	)
	.expect("identity");

	let Generator_Miss = Incremental::Probe(
		&Fixture,

		&Generator_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Generator_Miss.Is_Hit());

	assert_eq!(
		Generator_Miss.Why(),

		Hosted::Stage::Why_Rebuilt::Generator_Changed
	);

	let Configuration_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-digest",

		"configuration-changed",
	)
	.expect("identity");

	let Configuration_Miss = Incremental::Probe(
		&Fixture,

		&Configuration_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Configuration_Miss.Is_Hit());

	assert_eq!(
		Configuration_Miss.Why(),

		Hosted::Stage::Why_Rebuilt::Configuration_Changed
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
