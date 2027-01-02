//! # Test::StageCache::Codegen::Run::SingleOutput::CodegenTierSingleOutputCachesColdWarmTamperAndDeleted: Tier single output caches cold/warm and handles tamper and deletion misses.

/// Tier single output caches cold/warm and handles tamper and deletion misses.
#[test]
fn CodegenTierSingleOutputCachesColdWarmTamperAndDeleted() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-tier");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::Tier;

	let Relative = "Element/Wind/Source/Utility/Tier.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold tier run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original = std::fs::read(&At).expect("tier output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm tier run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the tier output");

	std::fs::write(&At, b"// tampered tier\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "Tier").expect("tier marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("tier output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered tier run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete tier");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Tier")
		.expect("updated tier marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted tier output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted tier run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);
}

use Hosted::Stage::Cache::{Marker};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Capture,
		Marker_For,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
