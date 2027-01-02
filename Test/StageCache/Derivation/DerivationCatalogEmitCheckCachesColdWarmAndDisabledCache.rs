//! # Test::StageCache::Derivation::DerivationCatalogEmitCheckCachesColdWarmAndDisabledCache: Derivation::Catalog emit/check caches cold/warm and honours the disabled cache.

/// Derivation::Catalog emit/check caches cold/warm and honours the disabled cache.
#[test]
fn DerivationCatalogEmitCheckCachesColdWarmAndDisabledCache() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("derivation-catalog");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Domain = "tools.build-config";

	let Check_Stage = format!("{Domain}.Check");

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			Root,
		)
		.expect("registered derivation row")
		.expect("cold derivation emit")
		.is_empty()
	);

	let Cold = Capture::Last::Fn(Domain);

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, false);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-derivation", Domain)
			.expect("derivation marker");

	assert_eq!(Marker.Generator, "tools.build-config@1");

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(
		Marker.Outputs[0].At,
		Hosted::Derivation::Output_Identity_At(Domain)
	);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			Root,
		)
		.expect("registered derivation row")
		.expect("warm derivation emit")
		.is_empty()
	);

	let Warm = Capture::Last::Fn(Domain);

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Check_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			Root,
		)
		.expect("registered derivation row")
		.expect("warm derivation check")
		.is_empty()
	);

	let Checked = Capture::Last::Fn(&Check_Stage);

	Assert_Stage(&Checked, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Input change: a declared fingerprint file enters the key and the next
	// emit misses with Input_Changed, records the new identity row and hits
	// again on the following run.
	Scratch::Write::Fn(Root, ".cargo/config.toml", "[build]\njobs = 1\n");

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			Root,
		)
		.expect("registered derivation row")
		.expect("input-changed derivation emit")
		.is_empty()
	);

	let Input_Changed = Capture::Last::Fn(Domain);

	Assert_Stage(
		&Input_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		false,
	);

	let (Changed_Identity, _) =
		Marker_For::Fn(Root, "maintain-derivation", Domain)
			.expect("updated derivation marker");

	assert_ne!(Changed_Identity.Input_Digest, Identity.Input_Digest);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			Root,
		)
		.expect("registered derivation row")
		.expect("healed derivation emit")
		.is_empty()
	);

	Assert_Stage(
		&Capture::Last::Fn(Domain),
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	// Cache disabled: Emit_One and Check_One still derive, report
	// Uncached/Cache_Disabled and record no marker.
	let Disabled = Scratch_Temp("derivation-catalog-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			&Disabled.Root,
		)
		.expect("registered derivation row")
		.expect("disabled derivation emit")
		.is_empty()
	);

	let Disabled_Emit = Capture::Last::Fn(Domain);

	Assert_Stage(
		&Disabled_Emit,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		false,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-derivation", Domain),
		0
	);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Check_One(
			Domain,
			&Hosted::Derivation::Machine::New(),
			&Disabled.Root,
		)
		.expect("registered derivation row")
		.expect("disabled derivation check")
		.is_empty()
	);

	let Disabled_Check = Capture::Last::Fn(&Check_Stage);

	Assert_Stage(
		&Disabled_Check,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		false,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-derivation", Domain),
		0
	);
}

use Hosted::Stage::Cache::{Identity, Marker};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Scratch,
	Serial,
	Stage::{
		Bumped_Configuration,
		Bumped_Generator,
		Bumped_Input,
		Capture,
		Marker_Count,
		Marker_For,
		Probe_Why,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
