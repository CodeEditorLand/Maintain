//! # Provenance::Digest::Test::SessionFreshnessMatchesCanonicalFreshnessForUnchangedChangedAndRemovedRows: session freshness matches canonical freshness for unchanged, changed and removed rows

#[test]
fn Fn()
 {
	let Temp = Temp("session-fresh");

	let Root = &Temp.Root;

	std::fs::create_dir_all(Root.join("Inputs/Tree"))
		.expect("create input tree");

	std::fs::write(Root.join("Inputs/One.txt"), "one\n")
		.expect("write one");

	std::fs::write(Root.join("Inputs/Tree/Two.txt"), "two\n")
		.expect("write two");

	std::fs::write(Root.join("Outputs.txt"), "out\n")
		.expect("write output");

	let Inputs = vec![
		Hosted::Certificate::DigestRow::From_File(Root, "Inputs/One.txt")
			.expect("file row"),
		Hosted::Certificate::DigestRow::From_Directory(Root, "Inputs/Tree")
			.expect("directory row"),
		Hosted::Certificate::DigestRow::From_Glob(Root, "Inputs/*.txt")
			.expect("glob row"),
	];

	let Outputs = vec![
		Hosted::Certificate::DigestRow::From_File(Root, "Outputs.txt")
			.expect("output row")
			.With_Policy("CheckedIn"),
	];

	let Certificate = Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Hosted::Derivation::Key(String::new()),

		Key: Hosted::Derivation::Key(String::new()),

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs: Inputs.clone(),

		Outputs: Outputs.clone(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::new(),

		Policy: String::new(),

		Metadata: Default::default(),
	};

	let Check = |Session: &Session<'_>| {
		let Canonical = Fresh_Certificate(&Certificate, Root);

		let Sessioned =
			Fresh_Certificate_Session(&Certificate, Root, Session);

		assert_eq!(Sessioned, Canonical);

		Canonical
	};

	let Live = Session::New(Root, None);

	assert!(Check(&Live).is_empty());

	// A repeated check in one session and a fresh session both agree with
	// the canonical full verifier.
	assert!(Check(&Live).is_empty());

	assert!(Check(&Session::New(Root, None)).is_empty());

	// Changed file content inside the directory subtree.
	std::fs::write(Root.join("Inputs/Tree/Two.txt"), "changed\n")
		.expect("change two");

	let Changed = Check(&Session::New(Root, None));

	assert!(Changed.iter().any(|Each| Each.Code == "StaleInput"));

	// Removed directory subtree member.
	std::fs::remove_file(Root.join("Inputs/Tree/Two.txt"))
		.expect("remove two");

	let Removed = Check(&Session::New(Root, None));

	assert!(Removed.iter().any(|Each| Each.Code == "StaleInput"));

	// Changed output file.
	std::fs::write(Root.join("Outputs.txt"), "drifted\n")
		.expect("change output");

	let Drifted = Check(&Session::New(Root, None));

	assert!(Drifted.iter().any(|Each| Each.Code == "DriftedOutput"));
}

use super::Temp::Fn as Temp;

use crate::Provenance::Digest::Certificate::{Fresh_Certificate::Fn as Fresh_Certificate, Fresh_Certificate_Session::Fn as Fresh_Certificate_Session};
use crate::Provenance::Digest::Session::Struct as Session;
