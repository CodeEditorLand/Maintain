//! # Derivation::Catalog::Test::FileArtifactEmitCachesColdWarmAndExplainsChanges: FileArtifactEmitCachesColdWarmAndExplainsChanges
//!
//! ## Contract
//!
//! - Test body and negative controls preserved verbatim from the former inline `Catalog::Test` module; the test is named `Fn` per the nameless leaf convention.
//!
//! ## Limits
//!
//! - Test-only; writes only under the OS temp directory and removes it.

#[test]
fn Fn() {
	let _Serial =
		STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

	CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("file-artifact");

	let Root = &Temp.Root;

	let Source = Root.join("source.txt");

	std::fs::write(&Source, b"alpha").expect("write source");

	let Input =
		FileArtifactInput { Root: Root.clone(), Source: Source.clone() };

	let At = Root.join("file-artifact.txt");

	let First = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("first emit");

	assert_eq!(First.len(), 1);

	assert_eq!(First[0].Path, At);

	assert!(First[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "alpha");

	let First_Record = Captured_Stage(FileArtifactDomain::ID);

	assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	let Marker = Read_Marker::<FileArtifactDomain>(Root, &Input);

	assert_eq!(Marker.Outputs, vec![File_Artifact_Marker_Output(&At)]);

	let Before = std::fs::metadata(&At)
		.and_then(|Each| Each.modified())
		.expect("artifact metadata");

	let Second = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("second emit");

	assert_eq!(Second.len(), 1);

	assert!(!Second[0].Changed);

	let Second_Record = Captured_Stage(FileArtifactDomain::ID);

	assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Second_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);

	assert_eq!(
		std::fs::metadata(&At)
			.and_then(|Each| Each.modified())
			.expect("artifact metadata"),
		Before
	);

	// Input change: the source file enters the fingerprint, so the stage
	// misses with Input_Changed and rewrites the artifact.
	std::fs::write(&Source, b"beta").expect("change source");

	let Third = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("input-changed emit");

	assert_eq!(Third.len(), 1);

	assert!(Third[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

	let Third_Record = Captured_Stage(FileArtifactDomain::ID);

	assert_eq!(Third_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Third_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	let Machine = Machine::New();

	let Derived = Machine
		.Derive::<FileArtifactDomain>(&Input)
		.expect("derive file artifact");

	let Identity = Identity_For::<FileArtifactDomain>(&Derived, &Machine);

	let Bumped_Generator = {
		let mut Bumped = Identity.clone();

		Bumped.Generator.push_str("+next");

		Bumped
	};

	assert_eq!(
		File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Generator)
			.Why(),
		Hosted::Stage::Why_Rebuilt::Generator_Changed
	);

	let Bumped_Configuration = {
		let mut Bumped = Identity.clone();

		Bumped.Configuration_Digest.push_str("+next");

		Bumped
	};

	assert_eq!(
		File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Configuration)
			.Why(),
		Hosted::Stage::Why_Rebuilt::Configuration_Changed
	);

	let Bumped_Input = {
		let mut Bumped = Identity.clone();

		Bumped.Input_Digest.push_str("+next");

		Bumped
	};

	assert_eq!(
		File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Input).Why(),
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	// Output deletion with the verified object intact restores the file and
	// hits without emitting changed bytes.
	std::fs::remove_file(&At).expect("delete artifact");

	let Restored = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("restored emit");

	assert_eq!(Restored.len(), 1);

	assert!(!Restored[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

	assert_eq!(
		Captured_Stage(FileArtifactDomain::ID).Cache,
		Hosted::Stage::Cache_Status::Hit
	);

	// Output deletion without its object misses with Output_Missing and the
	// body rewrites the artifact.
	std::fs::remove_file(&At).expect("delete artifact again");

	let Current = Read_Marker::<FileArtifactDomain>(Root, &Input);

	let Object = Hosted::Stage::Cache::Manager_Of(Root)
		.Root()
		.join("objects")
		.join(&Current.Outputs[0].Digest);

	if Object.is_file() {
		std::fs::remove_file(&Object).expect("remove object");
	}

	let Missing = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("output-missing emit");

	assert_eq!(Missing.len(), 1);

	assert!(Missing[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

	let Missing_Record = Captured_Stage(FileArtifactDomain::ID);

	assert_eq!(Missing_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Missing_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	// Output byte change without its object misses with Output_Changed and
	// the body rewrites the artifact.
	std::fs::write(&At, b"tampered\n").expect("tamper artifact");

	let Current = Read_Marker::<FileArtifactDomain>(Root, &Input);

	let Object = Hosted::Stage::Cache::Manager_Of(Root)
		.Root()
		.join("objects")
		.join(&Current.Outputs[0].Digest);

	if Object.is_file() {
		std::fs::remove_file(&Object).expect("remove object");
	}

	let Changed = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("output-changed emit");

	assert_eq!(Changed.len(), 1);

	assert!(Changed[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

	let Changed_Record = Captured_Stage(FileArtifactDomain::ID);

	assert_eq!(Changed_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Changed_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Identity_For::Fn as Identity_For;

use super::Temp::Struct as Temp;

use super::File_Artifact::{Domain as FileArtifactDomain, Input as FileArtifactInput};

use super::File_Artifact_Marker_Output::Fn as File_Artifact_Marker_Output;

use super::File_Artifact_Probe::Fn as File_Artifact_Probe;
