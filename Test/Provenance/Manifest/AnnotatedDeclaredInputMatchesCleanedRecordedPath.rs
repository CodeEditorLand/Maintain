//! # Test::Provenance::Manifest::AnnotatedDeclaredInputMatchesCleanedRecordedPath: a declared input with a test annotation is cleaned in the built manifest entry.

/// A declared input with a test annotation is cleaned in the built manifest entry.
#[test]
fn AnnotatedDeclaredInputMatchesCleanedRecordedPath() {
	let Root = Scratch("annotated-input");

	let Ledger = Ledger(&Root);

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

		let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;