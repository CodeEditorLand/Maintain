//! # Test::Provenance::Digest::DigestsAreRealSHA256: file, directory, glob and symbolic classification follow the documented canonical forms and a known SHA-256 vector.

/// File, directory, glob and symbolic classification follow the documented canonical forms and a known SHA-256 vector.
#[test]
fn DigestsAreRealSHA256() {
	let Root = Scratch("digests");

	Write(&Root.join("One.txt"), "hello");

	let (SHA, Bytes) =
		::Generator::Provenance::Digest::Tree::File::Fn(&Root.join("One.txt"))
			.expect("file digest");

	assert_eq!(
		SHA,
		"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
	);

	assert_eq!(Bytes, 5);

	Write(&Root.join("Tree/a.txt"), "a");

	Write(&Root.join("Tree/sub/b.txt"), "b");

	let First = ::Generator::Provenance::Digest::Tree::Directory::Fn(&Root.join("Tree"))
		.expect("tree digest");

	let Second = ::Generator::Provenance::Digest::Tree::Directory::Fn(&Root.join("Tree"))
		.expect("tree digest");

	assert_eq!(First, Second, "directory digest is deterministic");

	Write(&Root.join("Tree/sub/b.txt"), "changed");

	let Changed =
		::Generator::Provenance::Digest::Tree::Directory::Fn(&Root.join("Tree"))
			.expect("tree digest");

	assert_ne!(First.0, Changed.0, "a changed leaf changes the tree digest");

	let Glob = ::Generator::Provenance::Digest::Declared::Input::Fn(&Root, "Tree/*.txt");

	assert_eq!(Glob.Kind, "Glob");

	assert_eq!(Glob.SHA256.len(), 64);

	let Symbolic =
		::Generator::Provenance::Digest::Declared::Input::Fn(&Root, "Common::Route::Swallow");

	assert_eq!(Symbolic.Kind, "Symbolic");

	assert!(Symbolic.SHA256.is_empty());

	let Missing = ::Generator::Provenance::Digest::Declared::Input::Fn(
		&Root,
		"Element/Test/Absent.txt",
	);

	assert_eq!(Missing.Kind, "Missing");

	assert!(Missing.SHA256.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
