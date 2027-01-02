//! # Derivation::Catalog::Test::FileArtifactCheckUsesCacheWithoutWritingMarkers: FileArtifactCheckUsesCacheWithoutWritingMarkers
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

	let Temp = Temp::Create("file-artifact-check");

	let Root = &Temp.Root;

	let Source = Root.join("source.txt");

	std::fs::write(&Source, b"alpha").expect("write source");

	let Input =
		FileArtifactInput { Root: Root.clone(), Source: Source.clone() };

	let At = Root.join("file-artifact.txt");

	let Cold = super::super::Check_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("cold check");

	assert_eq!(Cold.len(), 1);

	assert!(Cold[0].contains("stale or missing"));

	let Check_Stage = format!("{}.Check", FileArtifactDomain::ID);

	let Cold_Record = Captured_Stage(&Check_Stage);

	assert_eq!(Cold_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Cold_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	assert_eq!(
		Hosted::Stage::Cache::Manager_Of(Root)
			.Entries()
			.into_iter()
			.filter(|Each| {
				Each.Namespace == "maintain-derivation"
					&& Each.Name == FileArtifactDomain::ID
			})
			.count(),
		0
	);

	let Emitted = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("emit");

	assert!(Emitted[0].Changed);

	let Marker = Read_Marker::<FileArtifactDomain>(Root, &Input);

	let Warm = super::super::Check_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("warm check");

	assert!(Warm.is_empty());

	let Warm_Record = Captured_Stage(&Check_Stage);

	assert_eq!(Warm_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(
		Warm_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Current
	);

	// A changed output is reported stale without writing bytes or a marker.
	std::fs::write(&At, b"tampered\n").expect("tamper artifact");

	let Stale = super::super::Check_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("stale check");

	assert_eq!(Stale.len(), 1);

	assert_eq!(
		std::fs::read_to_string(&At).expect("artifact"),
		"tampered\n"
	);

	let Stale_Record = Captured_Stage(&Check_Stage);

	assert_eq!(Stale_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Stale_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert_eq!(Read_Marker::<FileArtifactDomain>(Root, &Input), Marker);

	// The next write run restores the recorded bytes from the verified
	// object and hits.
	let Restored = super::super::Emit_Domain::Fn::<FileArtifactDomain>(
		Root,
		&Machine::New(),
		&Input,
	)
	.expect("restored emit");

	assert!(!Restored[0].Changed);

	assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "alpha");

	assert_eq!(
		Captured_Stage(FileArtifactDomain::ID).Cache,
		Hosted::Stage::Cache_Status::Hit
	);
}

use Hosted::Derivation::{Domain as _, Machine};

use super::Stage_Lock::STAGE_LOCK;

use super::Captured::CAPTURED;

use super::Capture_Guard::Struct as Capture_Guard;

use super::Captured_Stage::Fn as Captured_Stage;

use super::Read_Marker::Fn as Read_Marker;

use super::Temp::Struct as Temp;

use super::File_Artifact::{Domain as FileArtifactDomain, Input as FileArtifactInput};
