//! # Test::Validate::Incremental::Cache::incremental_outcome_cache_records_only_passes: Incremental outcome cache records only passes.

/// Incremental outcome cache records only passes.
#[test]
fn incremental_outcome_cache_records_only_passes() {

	let Fixture = Scratch("incremental-cache-pass-only");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"FailingCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let First = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"FailingCheck",
	);

	assert!(!First.Is_Hit());

	let Second = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"FailingCheck",
	);

	assert!(!Second.Is_Hit());

	assert_eq!(Second.Why(), Hosted::Stage::Why_Rebuilt::Cold);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Incremental::Cache_Inputs::Const as CACHE_INPUTS;
use crate::Support::Incremental::Cache_Configuration::Const as CACHE_CONFIG;
