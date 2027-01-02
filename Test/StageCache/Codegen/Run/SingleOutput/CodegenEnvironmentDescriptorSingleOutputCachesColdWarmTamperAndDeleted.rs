//! # Test::StageCache::Codegen::Run::SingleOutput::CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted: EnvironmentDescriptor single output caches cold/warm and handles tamper and deletion misses.

/// EnvironmentDescriptor single output caches cold/warm and handles tamper and deletion misses.
#[test]
fn CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-environment-descriptor");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::EnvironmentDescriptor;

	let Relative =
		"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold environment-descriptor run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original =
		std::fs::read(&At).expect("environment-descriptor output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm environment-descriptor run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the single output");

	std::fs::write(&At, b"// tampered environment descriptor\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentDescriptor")
			.expect("environment-descriptor marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("environment-descriptor output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered environment-descriptor run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete environment descriptor");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentDescriptor")
			.expect("updated environment-descriptor marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted environment-descriptor output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted environment-descriptor run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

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
