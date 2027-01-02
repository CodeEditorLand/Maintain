//! # Test::StageCache::StateAuthority::StateAuthorityPublishCachesHitAndExplainsChanges: StateAuthority::Derived::Publish::Fn hits by recorded identity and explains each miss.

/// StateAuthority::Derived::Publish::Fn hits by recorded identity and explains each miss.
#[test]
fn StateAuthorityPublishCachesHitAndExplainsChanges() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("state-authority");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Identity = Prepare_StateAuthority_Root(Root, true);

	let Store = Store_Path(Root);

	Capture::Clear::Fn();

	assert_eq!(::StateAuthority::Derived::Publish::Fn(Root).expect("hit publish"), 0);

	let Hit = Capture::Last::Fn("Maintain.StateAuthority");

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	// The hit returned Ok(0) without deriving: the synthetic seeded section is
	// still what the store holds.
	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("state authority rows"),
		vec![StateAuthority_Row("Authority")]
	);

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-state-authority", "publish")
			.expect("state authority marker");

	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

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

	// Input change: changing one fingerprinted bridge source changes the
	// derivation key and the marker identity explains Input_Changed.
	Scratch::Write::Fn(
		Root,
		"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
		"// changed bridge input\n",
	);

	let Changed_Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain::Struct::Struct>(
			&::StateAuthority::Model::Input::Struct::Struct::New(Root),
		)
		.expect("changed state authority key");

	assert_ne!(Changed_Key.0, Identity.Input_Digest);

	let mut Changed_Input = Identity.clone();

	Changed_Input.Input_Digest = Changed_Key.0;

	assert_eq!(
		Probe_Why::Fn(Root, &Changed_Input, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output changed: replacing the published section rows makes the recorded
	// output stale.
	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		&[StateAuthority_Row("Other")],
	)
	.expect("change StateAuthority rows");

	assert_eq!(
		Probe_Why::Fn(Root, &Identity, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Output_Changed)
	);

	// Output missing: removing the store removes the section.
	std::fs::remove_file(&Store).expect("remove store");

	assert_eq!(
		Probe_Why::Fn(Root, &Identity, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Output_Missing)
	);

	// Cold root: the same identity has no marker and the probe is Miss/Cold.
	let Cold = Scratch_Temp("state-authority-cold");

	let _Cold_Environment = Environment::Cache::Fn(&Cold.Root, true);

	let Cold_Identity = Prepare_StateAuthority_Root(&Cold.Root, false);

	assert_eq!(
		Probe_Why::Fn(&Cold.Root, &Cold_Identity, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				&Cold.Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Cold)
	);

	assert_eq!(
		Marker_Count::Fn(&Cold.Root, "maintain-state-authority", "publish"),
		0
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled and the stage
	// never records a marker.
	let Disabled = Scratch_Temp("state-authority-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	let Disabled_Identity = Prepare_StateAuthority_Root(&Disabled.Root, false);

	assert_eq!(
		Probe_Why::Fn(&Disabled.Root, &Disabled_Identity, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				&Disabled.Root,
				Outputs,
			)
		}),
		(Cache_Status::Uncached, Why_Rebuilt::Cache_Disabled)
	);

	Capture::Clear::Fn();

	let Disabled_Outcome = ::StateAuthority::Derived::Publish::Fn(&Disabled.Root);

	let Disabled_Record = Capture::Last::Fn("Maintain.StateAuthority");

	assert_eq!(Disabled_Record.Cache, Cache_Status::Uncached);

	assert_eq!(Disabled_Record.Success, Disabled_Outcome.is_ok());

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-state-authority", "publish"),
		0
	);
}

use Hosted::Stage::Cache::{Identity, Marker, Output};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Scratch,
	Serial,
	Stage::{
		Bumped_Configuration,
		Bumped_Generator,
		Capture,
		Marker_Count,
		Marker_For,
		Probe_Why,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Store_Path::Fn as Store_Path;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
use crate::Support::StateAuthority::Prepare_StateAuthority_Root::Fn as Prepare_StateAuthority_Root;
use crate::Support::StateAuthority::StateAuthority_Row::Fn as StateAuthority_Row;
