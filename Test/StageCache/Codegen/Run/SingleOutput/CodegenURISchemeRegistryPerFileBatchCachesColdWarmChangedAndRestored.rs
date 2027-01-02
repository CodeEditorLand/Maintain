//! # Test::StageCache::Codegen::Run::SingleOutput::CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored: URISchemeRegistry per-file batch caches cold/warm, rewrites the changed output and restores the deleted output.

/// URISchemeRegistry per-file batch caches cold/warm, rewrites the changed output and restores the deleted output.
#[test]
fn CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-uri-scheme-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::URISchemeRegistry;

	let Outputs = [
		"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",
		"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",
		"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold uri-scheme-registry run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes =
				std::fs::read(&At).expect("uri-scheme-registry output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm uri-scheme-registry run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Original[1].0, b"// tampered uri scheme registry\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "URISchemeRegistry")
			.expect("uri-scheme-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("uri-scheme-registry output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed uri-scheme-registry run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(std::fs::read(&Original[1].0).expect("restored"), Original[1].1);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),
			Original[Index].2,
			"unchanged uri-scheme-registry sibling rewrote"
		);
	}

	let Before_Delete = [Modified(&Original[0].0), Modified(&Original[1].0)];

	std::fs::remove_file(&Original[2].0).expect("delete uri scheme registry");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "URISchemeRegistry")
			.expect("updated uri-scheme-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[2])
		.expect("deleted uri-scheme-registry row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted uri-scheme-registry run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(std::fs::read(&Original[2].0).expect("restored"), Original[2].1);

	assert_eq!(Modified(&Original[0].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[1].0), Before_Delete[1], "sibling rewrote");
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
