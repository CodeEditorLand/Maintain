//! # Test::StageCache::Registry::RegistryProjectionPublishCachesColdWarmAndOutputChanges: Registry::Projection::Publish caches cold/warm runs and explains output and stored-row changes.

/// Registry::Projection::Publish caches cold/warm runs and explains output and stored-row changes.
#[test]
fn RegistryProjectionPublishCachesColdWarmAndOutputChanges() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("projection");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let mut Expected = LibraryMaintain::Registry::Projection::Rows();

	Expected.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Store = Store_Path(Root);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("cold projection publish"),
		true
	);

	let Cold = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Published = Store::Derived::Read::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
	)
	.expect("published registry rows");

	assert_eq!(Published, Expected);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-registry-projection", "publish")
			.expect("projection marker");

	assert_eq!(
		Marker.Generator,
		format!(
			"Maintain.Registry.Projection@{}",
			GeneratorRegistry::Ledger::Generation::Const
		)
	);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("warm projection publish"),
		false
	);

	let Warm = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("published registry rows"),
		Expected
	);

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

	// Output deletion with the recorded section object intact restores the
	// section and hits without re-publishing.
	std::fs::remove_file(&Store).expect("remove store for restore");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored projection publish"),
		false
	);

	let Restored = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("restored registry rows"),
		Expected
	);

	// Output missing: removing the store and its recorded object misses with
	// Output_Missing and the publish recreates the current rows.
	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	std::fs::remove_file(&Store).expect("remove store");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-missing projection publish"),
		true
	);

	let Output_Missing = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Missing,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("republished registry rows"),
		Expected
	);

	// Output changed with the recorded section object intact: the changed
	// rows are restored from the verified section object and hit.
	let Other = vec![Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,

		Key: String::from("Header"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Kind"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Header",
			)),
		}],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}];

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		&Other,
	)
	.expect("replace registry rows");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored output-changed projection publish"),
		false
	);

	let Restored_Changed = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Restored_Changed,
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("restored changed registry rows"),
		Expected
	);

	// Output changed with no recorded object: the stage misses with
	// Output_Changed and republishes the typed rows.
	let (_, Republished) =
		Marker_For::Fn(Root, "maintain-registry-projection", "publish")
			.expect("republished projection marker");

	for Each in &Republished.Outputs {
		Remove_Output_Object(Root, Each);
	}

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		&Other,
	)
	.expect("replace registry rows again");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-changed projection publish"),
		true
	);

	let Output_Changed = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("restored registry rows"),
		Expected
	);

	// Cache disabled: the publish still writes the rows, reports
	// Uncached/Cache_Disabled and writes no marker.
	let Disabled = Scratch_Temp("projection-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(&Disabled.Root)
			.expect("disabled projection publish"),
		true
	);

	let Disabled_Record = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Disabled_Record,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store_Path(&Disabled.Root),
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("disabled published rows"),
		Expected
	);

	assert_eq!(
		Marker_Count::Fn(
			&Disabled.Root,
			"maintain-registry-projection",
			"publish"
		),
		0
	);
}

use Hosted::Stage::Cache::{Identity, Marker, Output};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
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
use crate::Support::Common::Store_Path::Fn as Store_Path;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
