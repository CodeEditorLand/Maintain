//! # Test::StageCache::Codegen::DirectoryFence::CodegenDirectoryFenceStageCachesColdWarmAndExplainsChanges: Codegen DirectoryFence caches cold/warm runs and explains each miss.

/// Codegen DirectoryFence caches cold/warm runs and explains each miss.
#[test]
fn CodegenDirectoryFenceStageCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen");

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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("declared output written");

			assert!(!Bytes.is_empty());

			(At, Bytes)
		})
		.collect();

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	assert_eq!(Marker.Generator, "Maintain.Codegen.DirectoryFence@1.0.0");

	assert_eq!(Marker.Outputs.len(), Outputs.len());

	assert!(Marker.Matches(&Identity));

	let Before: Vec<std::time::SystemTime> =
		Original.iter().map(|(At, _)| Modified(At)).collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm codegen run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	for (Index, (At, Bytes)) in Original.iter().enumerate() {
		assert_eq!(std::fs::read(At).expect("output readable"), *Bytes);

		assert_eq!(Modified(At), Before[Index], "warm run rewrote output");
	}

	// Input change: the declared input digest changes and the stage misses
	// with Input_Changed; the body reruns but its pre-render cache keeps the
	// output bytes and mtime unchanged.
	Scratch::Write::Fn(Root, Input_Path, "// changed declared input\n");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("input-changed codegen run"),
		false
	);

	let Input_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Input_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		false,
	);

	for (Index, (At, _)) in Original.iter().enumerate() {
		assert_eq!(Modified(At), Before[Index], "input change rewrote output");
	}

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("updated codegen marker");

	// Configuration change: a DryRun probe changes the dry-run configuration
	// digest while inputs and generator stay the same.
	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, true)
			.expect("dry-run codegen run"),
		false
	);

	let Configuration_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Configuration_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Configuration_Changed,
		false,
	);

	// A DryRun never records: the write marker is still the one above.
	let (After_Dry, _) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("marker after dry run");

	assert_eq!(After_Dry, Identity);

	// Generator/owner version change and the stale-identity reasons on the
	// recorded marker identity.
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

	// Output deletion with the verified object intact restores the file and
	// hits without running the generator body.
	let First_Output = &Marker.Outputs[0];

	let First_At = Root.join(&First_Output.At);

	std::fs::remove_file(&First_At).expect("delete output");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored codegen run"),
		false
	);

	let Restored = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		std::fs::read(&First_At).expect("restored output"),
		Original[0].1
	);

	// Output deletion without its object misses with Output_Missing and the
	// generator rewrites the declared output.
	std::fs::remove_file(&First_At).expect("delete output again");

	Remove_Output_Object(Root, First_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-missing codegen run"),
		true
	);

	let Output_Missing = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Output_Missing,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&First_At).expect("rewritten output"),
		Original[0].1
	);

	// Output byte change without its object misses with Output_Changed and the
	// generator rewrites the declared output.
	std::fs::write(&First_At, b"tampered output\n").expect("tamper output");

	Remove_Output_Object(Root, First_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-changed codegen run"),
		true
	);

	let Output_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Output_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&First_At).expect("rewritten output"),
		Original[0].1
	);

	// Cache disabled: the body runs, the stage reports Uncached/Cache_Disabled
	// and neither the generator marker nor the pre-render marker is written.
	let Disabled = Scratch_Temp("codegen-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(
			&Disabled.Root,
			Operation,
			false
		)
		.expect("disabled codegen run"),
		true
	);

	let Disabled_Record = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Disabled_Record,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	for Relative in Outputs {
		assert!(Disabled.Root.join(Relative).is_file());
	}

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-codegen", "DirectoryFence"),
		0
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-codegen-render", Outputs[0]),
		0
	);
}

use std::path::PathBuf;

use Hosted::Stage::Cache::{Identity, Marker, Output};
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
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
