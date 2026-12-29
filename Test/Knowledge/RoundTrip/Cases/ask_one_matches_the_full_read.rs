//! # Test::Knowledge::RoundTrip::Cases::ask_one_matches_the_full_read: Ask::One returns the full-read record and keeps its missing-pair wording.

/// `Knowledge::Ask::One::One` reads the same record as `Knowledge::Ask::Fn::Fn`
/// and names an absent pair the same way.
#[test]
fn Fn() {
	let Root:PathBuf = std::env::temp_dir()
		.join(format!("Maintain-Knowledge-Ask-One-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Tree = Root.join("tree");

	std::fs::create_dir_all(&Tree).expect("tree directory");

	std::fs::write(Tree.join("one.js"), "alpha").expect("tree file");

	let Store_Path = Root.join("Knowledge.redb");

	let Published = Store::Runtime::Publish::Fn(
		&Store_Path,
		"Rest",
		"Tree",
		&Tree.display().to_string(),
		"Server",
	)
	.expect("publishes");

	let One = LibraryMaintain::Knowledge::Ask::One::One(&Store_Path, "Rest", "Tree")
		.expect("the published pair is found");

	let Full = LibraryMaintain::Knowledge::Ask::Fn::Fn(&Store_Path, None)
		.expect("the full read finds the record");

	let Row = Full
		.iter()
		.find(|Each| Each.Element == "Rest" && Each.Kind == "Tree")
		.expect("the full read holds the record");

	assert_eq!(
		&One, Row,
		"the keyed read returns the same record shape as the full read"
	);

	assert_eq!(One.Digest, Published.Digest);

	assert_eq!(One.Round, 0);

	assert_eq!(
		One.Schema,
		LibraryMaintain::Knowledge::Record::Artefact::Schema::Const
	);

	let Absent = LibraryMaintain::Knowledge::Ask::One::One(&Store_Path, "Rest", "Absent")
		.expect_err("an absent pair is refused");

	assert_eq!(Absent, "no artefact published for `Rest/Absent`");

	let Missing = Root.join("Absent.redb");

	let Missing_Fault =
		LibraryMaintain::Knowledge::Ask::One::One(&Missing, "Rest", "Tree")
			.expect_err("an absent store is refused");

	assert!(
		Missing_Fault.contains("store absent"),
		"the store refusal keeps its wording: {Missing_Fault}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;
