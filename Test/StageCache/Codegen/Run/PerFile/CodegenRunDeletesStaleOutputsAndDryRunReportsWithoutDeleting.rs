//! # Test::StageCache::Codegen::Run::PerFile::CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting: Codegen run deletes stale outputs while dry-run reports without deleting or recording.

/// Codegen run deletes stale outputs while dry-run reports without deleting or recording.
#[test]
fn CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-stale");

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

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	// Seed the verb slot with a previous marker that recorded an extra
	// plain-file output the current declaration no longer lists, under an older
	// input digest.
	let Stale_Relative =
		"Element/Maintain/Configuration/Source/Gate/Shell/Stale.rs";

	let Stale_At =
		Scratch::Write::Fn(Root, Stale_Relative, "// stale generated output\n");

	let Stale_Digest =
		Hosted::Digest::File::Fn(&Stale_At).expect("stale digest");

	let mut Old_Outputs = Marker.Outputs.clone();

	Old_Outputs.push(Output {
		At: String::from(Stale_Relative),

		Digest: Stale_Digest,
	});

	let Old_Identity = Identity.clone().With_Input("previous-input-digest");

	let Old_Marker = Marker::New(
		"Codegen.DirectoryFence",
		&Old_Identity,
		&Digest_Outputs(&Old_Outputs),
		Old_Outputs,
	);

	assert!(
		Hosted::Stage::Cache::Record(
			&Manager_Of(Root),
			Root,
			&Old_Identity,
			&Old_Marker,
		),
		"seed previous marker"
	);

	// Dry run: reports the stale output without deleting it and records
	// nothing.
	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, true)
			.expect("dry stale codegen run"),
		true
	);

	assert!(Stale_At.is_file(), "a dry run must not delete the stale output");

	let Dry = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Dry,
		Cache_Status::Miss,
		Why_Rebuilt::Configuration_Changed,
		true,
	);

	let (After_Dry, After_Dry_Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("marker after dry run");

	assert_eq!(After_Dry, Old_Identity);

	assert_eq!(After_Dry_Marker.Outputs.len(), Outputs.len() + 1);

	// Real run: deletes the stale plain-file output, leaves the current outputs
	// untouched through the per-file cache, and records only declared outputs.
	let Before: Vec<std::time::SystemTime> =
		Outputs.iter().map(|Relative| Modified(&Root.join(Relative))).collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("real stale codegen run"),
		true
	);

	assert!(!Stale_At.exists(), "the stale output is deleted");

	for (Index, Relative) in Outputs.iter().enumerate() {
		assert_eq!(
			Modified(&Root.join(Relative)),
			Before[Index],
			"current output rewrote"
		);
	}

	let Real = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Real, Cache_Status::Miss, Why_Rebuilt::Input_Changed, true);

	let (New_Identity, New_Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("new codegen marker");

	assert_eq!(New_Marker.Outputs.len(), Outputs.len());

	assert!(
		New_Marker.Outputs.iter().all(|Each| Each.At != Stale_Relative),
		"the new marker records only declared outputs"
	);

	assert_ne!(New_Identity.Input_Digest, Old_Identity.Input_Digest);
}

use Hosted::Stage::Cache::{Digest_Outputs, Identity, Manager_Of, Marker, Output};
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
