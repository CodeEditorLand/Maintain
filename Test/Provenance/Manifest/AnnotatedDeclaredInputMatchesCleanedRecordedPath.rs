//! # Test::Provenance::Manifest::AnnotatedDeclaredInputMatchesCleanedRecordedPath: a declared input with a test annotation matches its cleaned recorded path.

/// A declared input with a test annotation matches its cleaned recorded path.
#[test]
fn AnnotatedDeclaredInputMatchesCleanedRecordedPath() {
	let Root = Scratch("annotated-input");

	let mut Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	let Entry = Manifest
		.Generators
		.iter()
		.find(|Each| Each.ID == "Test.Generator")
		.expect("generator entry");

	assert_eq!(Entry.Inputs.len(), 1);

	assert_eq!(Entry.Inputs[0].Path, "Element/Test/Input.txt");

	assert_eq!(Entry.Inputs[0].Kind, "File");

	assert_eq!(Entry.Inputs[0].SHA256.len(), 64);

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	let Fresh = Provenance::Check::Fn_From(&Root, &Ledger)
		.expect("annotated fresh check");

	assert!(
		Fresh.is_empty(),
		"annotated declared input matches its cleaned recorded path: {Fresh:?}"
	);

	// The annotation is metadata only: drift of the real file is still
	// reported under the canonical path, never hidden by the annotation.
	Write(&Root.join("Element/Test/Input.txt"), "input-v2\n");

	let Stale = Provenance::Check::Fn_From(&Root, &Ledger)
		.expect("annotated stale check");

	assert!(
		Stale.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::StaleInput
				&& Each.ID == "Test.Generator"
				&& Each.Path == "Element/Test/Input.txt"
		}),
		"annotated input drift is still a StaleInput: {Stale:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
