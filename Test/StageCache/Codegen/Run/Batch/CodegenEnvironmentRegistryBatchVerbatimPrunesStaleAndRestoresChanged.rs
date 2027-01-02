//! # Test::StageCache::Codegen::Run::Batch::CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged: EnvironmentRegistry verbatim batch prunes stale files and restores the changed output.

/// EnvironmentRegistry verbatim batch prunes stale files and restores the changed output.
#[test]
fn CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-environment-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Registry::Codegen::Table::VerbTable::Enum::EnvironmentRegistry;

	let Directory = "Element/Common/TypeScript/Generated/EnvironmentRegistry";

	let Reader =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts";

	let Console =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Console.ts";

	let Stale =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Stale.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold environment-registry run"),
		true
	);

	let Cold = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Reader_At = Root.join(Reader);

	let Console_At = Root.join(Console);

	let Original_Reader = std::fs::read(&Reader_At).expect("reader written");

	let Original_Console = std::fs::read(&Console_At).expect("console written");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm environment-registry run"),
		false
	);

	let Warm = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Reader_At, b"// tampered reader\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Reader)
		.expect("reader output row");

	Remove_Output_Object(Root, Row);

	let Console_Before = Modified(&Console_At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed environment-registry run"),
		true
	);

	let Changed = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&Reader_At).expect("restored reader"),
		Original_Reader
	);

	assert_eq!(
		Modified(&Console_At),
		Console_Before,
		"unchanged environment-registry sibling rewrote"
	);

	// A stale file under the generated directory is pruned when a miss reruns
	// the verb, while the changed Console artifact is restored.
	std::fs::write(Root.join(Stale), b"// stale owner\n").expect("stale file");

	std::fs::write(&Console_At, b"// tampered console\n")
		.expect("tamper console");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("updated environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Console)
		.expect("console output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("pruned environment-registry run"),
		true
	);

	let Pruned = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Pruned,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert!(
		!Root.join(Stale).exists(),
		"stale environment-registry file pruned"
	);

	assert_eq!(
		std::fs::read(&Console_At).expect("restored console"),
		Original_Console
	);

	std::fs::remove_file(&Reader_At).expect("delete reader");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("deleted environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Reader)
		.expect("deleted reader row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted environment-registry run"),
		true
	);

	let Restored = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Restored,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&Reader_At).expect("restored reader"),
		Original_Reader
	);

	assert!(Root.join(Directory).is_dir());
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
