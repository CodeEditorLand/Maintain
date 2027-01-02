//! # Test::StageCache::Codegen::Run::SingleOutput::CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted: PathLayout single output caches cold/warm and handles tamper and deletion misses.

/// PathLayout single output caches cold/warm and handles tamper and deletion misses.
#[test]
fn CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-path-layout");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::PathLayout;

	let Relative = "Element/Common/TypeScript/Generated/PathLayout.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold path-layout run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original = std::fs::read(&At).expect("path-layout output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm path-layout run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the single output");

	std::fs::write(&At, b"// tampered path layout\n").expect("tamper");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "PathLayout")
		.expect("path-layout marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("path-layout output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered path-layout run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete path layout");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "PathLayout")
		.expect("updated path-layout marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted path-layout output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted path-layout run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.PathLayout");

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
