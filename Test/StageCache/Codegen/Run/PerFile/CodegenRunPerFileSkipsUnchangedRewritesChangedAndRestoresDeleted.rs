//! # Test::StageCache::Codegen::Run::PerFile::CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted: Codegen per-file run skips unchanged outputs, rewrites changed outputs and restores deleted ones.

/// Codegen per-file run skips unchanged outputs, rewrites changed outputs and restores deleted ones.
#[test]
fn CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-per-file");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::DirectoryFence;

	let Outputs = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
		"Element/Maintain/RunWatcher/Source/Skip.rs",
		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	let Input_Path =
		"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs";

	Scratch::Write::Fn(Root, Input_Path, "// seed declared input\n");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),
		true
	);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("declared output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	// One changed output: tamper the middle artifact and drop its cached object
	// so the verb cache misses Output_Changed and the generator runs; the
	// per-file pre-render cache rewrites only that artifact.
	std::fs::write(&Original[1].0, b"tampered output\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	let Tampered_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("tampered output row");

	Remove_Output_Object(Root, Tampered_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("per-file changed codegen run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("rewritten output"),
		Original[1].1
	);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),
			Original[Index].2,
			"unchanged sibling rewrote"
		);
	}

	// One deleted output: remove the first artifact and its cached object; the
	// verb misses Output_Missing and the per-file cache restores only that
	// artifact while the sibling artifacts stay untouched.
	let Before_Delete = [Modified(&Original[1].0), Modified(&Original[2].0)];

	std::fs::remove_file(&Original[0].0).expect("delete output");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("updated codegen marker");

	let Deleted_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("deleted output row");

	Remove_Output_Object(Root, Deleted_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("per-file deleted codegen run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored output"),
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
	Scratch,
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
