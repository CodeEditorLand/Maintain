//! # Test::Validate::Incremental::Outcome::incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records: Incremental bypass scope forces cache disabled misses and skips records.

/// Incremental bypass scope forces cache disabled misses and skips records.
#[test]
fn incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records() {

	assert!(!Incremental::Bypass_Active());

	let Fixture = Scratch("bypass-scope");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"BypassCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	));

	assert!(Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	)
	.Is_Hit());

	{
		let _Outer = Incremental::Bypass_Scope::Enter();

		assert!(Incremental::Bypass_Active());

		let Miss = Incremental::Probe(
			&Fixture,

			&Identity,

			Incremental::Stage_Gate,

			"BypassCheck",
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Cache(), Hosted::Stage::Cache_Status::Uncached);

		assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Cache_Disabled);

		assert!(!Incremental::Record(
			&Fixture,

			&Identity,

			Incremental::Stage_Gate,

			"BypassCheck",
		));

		{
			let _Inner = Incremental::Bypass_Scope::Enter();

			assert!(Incremental::Bypass_Active());
		}

		assert!(Incremental::Bypass_Active());
	}

	assert!(!Incremental::Bypass_Active());

	assert!(Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	)
	.Is_Hit());

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Incremental::Cache_Inputs::Const as CACHE_INPUTS;
use crate::Support::Incremental::Cache_Configuration::Const as CACHE_CONFIG;
