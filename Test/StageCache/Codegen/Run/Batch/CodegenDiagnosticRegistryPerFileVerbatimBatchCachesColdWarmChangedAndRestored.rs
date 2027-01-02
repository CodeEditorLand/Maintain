//! # Test::StageCache::Codegen::Run::Batch::CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored: DiagnosticRegistry verbatim batch caches cold/warm, rewrites the changed output and restores the deleted output.

/// DiagnosticRegistry verbatim batch caches cold/warm, rewrites the changed output and restores the deleted output.
#[test]
fn CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored()
 {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-diagnostic-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::DiagnosticRegistry;

	let Outputs = [
		"Element/Common/TypeScript/Function/DiagnosticRegistry.ts",
		"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold diagnostic run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("diagnostic output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm diagnostic run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Original[0].0, b"// tampered diagnostic\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DiagnosticRegistry")
			.expect("diagnostic marker");

	let Tampered = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("tampered diagnostic row");

	Remove_Output_Object(Root, Tampered);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed diagnostic run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored diagnostic"),
		Original[0].1
	);

	assert_eq!(
		Modified(&Original[1].0),
		Original[1].2,
		"unchanged diagnostic sibling rewrote"
	);

	let Before_Delete = Modified(&Original[0].0);

	std::fs::remove_file(&Original[1].0).expect("delete diagnostic");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DiagnosticRegistry")
			.expect("updated diagnostic marker");

	let Deleted = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("deleted diagnostic row");

	Remove_Output_Object(Root, Deleted);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored diagnostic run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("restored diagnostic"),
		Original[1].1
	);

	assert_eq!(Modified(&Original[0].0), Before_Delete, "sibling rewrote");
}

use std::path::PathBuf;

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
