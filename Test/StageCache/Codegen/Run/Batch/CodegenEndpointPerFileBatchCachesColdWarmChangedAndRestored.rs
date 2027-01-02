//! # Test::StageCache::Codegen::Run::Batch::CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored: Endpoint per-file batch caches cold/warm, rewrites the changed output and restores the deleted output.

/// Endpoint per-file batch caches cold/warm, rewrites the changed output and restores the deleted output.
#[test]
fn CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-endpoint");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::Endpoint;

	let Outputs = [
		"Element/Common/Configuration/Source/Generated/Endpoint.rs",
		"Element/Common/TypeScript/Generated/Endpoint.ts",
		"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold endpoint run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("endpoint output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm endpoint run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	// Tamper one output and drop its object: the batch re-renders only that
	// missed artifact while sibling mtimes stay unchanged.
	std::fs::write(&Original[1].0, b"tampered endpoint\n").expect("tamper");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Endpoint")
		.expect("endpoint marker");

	let Tampered = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("tampered endpoint row");

	Remove_Output_Object(Root, Tampered);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed endpoint run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("restored endpoint"),
		Original[1].1
	);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),
			Original[Index].2,
			"unchanged endpoint sibling rewrote"
		);
	}

	// Delete one output and its object: only that artifact is restored.
	let Before_Delete = [Modified(&Original[1].0), Modified(&Original[2].0)];

	std::fs::remove_file(&Original[0].0).expect("delete endpoint");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Endpoint")
		.expect("updated endpoint marker");

	let Deleted = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("deleted endpoint row");

	Remove_Output_Object(Root, Deleted);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored endpoint run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored endpoint"),
		Original[0].1
	);

	assert_eq!(Modified(&Original[1].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[2].0), Before_Delete[1], "sibling rewrote");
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
