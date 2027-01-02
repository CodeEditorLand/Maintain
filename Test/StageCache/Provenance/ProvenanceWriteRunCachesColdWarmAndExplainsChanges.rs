//! # Test::StageCache::Provenance::ProvenanceWriteRunCachesColdWarmAndExplainsChanges: Provenance::Run write stage caches cold/warm and explains input, configuration and generator changes.

/// Provenance::Run write stage caches cold/warm and explains input, configuration and generator changes.
#[test]
fn ProvenanceWriteRunCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("provenance");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	// Seed the generation registry section the manifest records as a ledger
	// output so the cold and warm semantic manifest fingerprints are stable.
	LibraryMaintain::Registry::Projection::Publish(Root)
		.expect("seed generation registry section");

	// One declared ledger input makes the semantic manifest fingerprint
	// concrete on the scratch root without touching the repository tree.
	Scratch::Write::Fn(Root, "Element/Sky/Public/product.json", "{\"a\":1}\n");

	Capture::Clear::Fn();

	let Cold = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("cold provenance");

	assert!(Cold.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Miss,
		Why_Rebuilt::Cold,
		true,
	);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("provenance write marker");

	assert_eq!(Marker.Outputs.len(), 2);

	assert_eq!(
		Marker.Outputs[0].At,
		"Target/Knowledge.redb#DerivedProvenanceLedger"
	);

	assert_eq!(
		Marker.Outputs[1].At,
		"Target/Knowledge.redb#DerivedGenerationRegistry"
	);

	assert_eq!(Marker.Generator, "Maintain.Provenance@1");

	let Store = Store_Path(Root);

	let Before = Modified(&Store);

	Capture::Clear::Fn();

	let Warm = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("warm provenance");

	assert!(!Warm.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert_eq!(
		Before,
		Modified(&Store),
		"a warm hit must not rewrite the store"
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

	// Input change: the declared input digest changes the Deriver base key.
	Scratch::Write::Fn(Root, "Element/Sky/Public/product.json", "{\"a\":2}\n");

	Capture::Clear::Fn();

	let Changed = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("input-changed provenance");

	assert!(Changed.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		true,
	);

	let (Changed_Identity, _) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("updated provenance marker");

	assert_ne!(Changed_Identity.Input_Digest, Identity.Input_Digest);

	Capture::Clear::Fn();

	let Healed = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("healed provenance");

	assert!(!Healed.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	// Clearing only the provenance ledger section keeps the semantic manifest
	// fingerprint stable; the recorded section object restores the rows and
	// the run hits without rewriting the manifest.
	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,
		&[],
	)
	.expect("clear provenance ledger section");

	Capture::Clear::Fn();

	let Restored = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("restored provenance");

	assert!(!Restored.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert!(
		!Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,
		)
		.expect("restored provenance rows")
		.is_empty()
	);

	// Clearing the section and removing its recorded object misses with
	// Output_Missing and rebuilds.
	let (_, Current_Marker) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("current provenance marker");

	for Each in &Current_Marker.Outputs {
		if Each.At == "Target/Knowledge.redb#DerivedProvenanceLedger" {
			Remove_Output_Object(Root, Each);
		}
	}

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,
		&[],
	)
	.expect("clear provenance ledger section");

	Capture::Clear::Fn();

	let Rebuilt = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("rebuilt provenance");

	assert!(Rebuilt.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	// Cache disabled: the body still runs, reports Uncached/Cache_Disabled
	// and records no marker.
	let Disabled = Scratch_Temp("provenance-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Scratch::Write::Fn(&Disabled.Root, "Element/Sky/Public/product.json", "{}");

	Capture::Clear::Fn();

	let Uncached = LibraryMaintain::Provenance::Run::Fn(&Disabled.Root, false)
		.expect("disabled provenance");

	assert!(Uncached.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-provenance", "write"),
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
use crate::Support::Common::Store_Path::Fn as Store_Path;
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
