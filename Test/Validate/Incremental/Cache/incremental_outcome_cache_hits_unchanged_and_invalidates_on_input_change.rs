//! # Test::Validate::Incremental::Cache::incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change: Incremental outcome cache hits unchanged and invalidates on input change.

/// Incremental outcome cache hits unchanged and invalidates on input change.
#[test]
fn incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change() {

	let Fixture = Scratch("incremental-cache-input");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"SampleCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Probe = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Hosted::Stage::Why_Rebuilt::Cold);

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	));

	let Hit = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(Hit.Is_Hit());

	assert_eq!(Hit.Cache(), Hosted::Stage::Cache_Status::Hit);

	Write_Fixture(&Fixture, "Source/Input.txt", "two\n");

	let Changed = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"SampleCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert_ne!(Identity.Input_Digest, Changed.Input_Digest);

	let Miss = Incremental::Probe(
		&Fixture,

		&Changed,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(!Miss.Is_Hit());

	assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Incremental::Cache_Inputs::Const as CACHE_INPUTS;
use crate::Support::Incremental::Cache_Configuration::Const as CACHE_CONFIG;
