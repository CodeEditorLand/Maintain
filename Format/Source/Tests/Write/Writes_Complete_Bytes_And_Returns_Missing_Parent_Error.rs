//! # Format::Tests::Write::Writes_Complete_Bytes_And_Returns_Missing_Parent_Error: Assert the shared write helper writes complete bytes and returns a permanent missing-parent error.

/// Assert the write helper writes and overwrites the complete bytes and
/// returns the error unchanged when the parent directory is missing.
#[test]
fn Writes_Complete_Bytes_And_Returns_Missing_Parent_Error() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Write-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("the temporary fixture directory is created");

	let At = Root.join("Note.txt");

	crate::Write::Fn(&At, b"alpha").expect("the write succeeds");

	assert_eq!(
		std::fs::read(&At).expect("the written file is read"),
		b"alpha".to_vec()
	);

	crate::Write::Fn(&At, b"xy").expect("the overwrite succeeds");

	assert_eq!(
		std::fs::read(&At).expect("the overwritten file is read"),
		b"xy".to_vec()
	);

	let Missing = Root.join("Absent").join("Note.txt");

	assert!(
		crate::Write::Fn(&Missing, b"x").is_err(),
		"a missing parent is a permanent I/O error returned unchanged"
	);

	assert!(!Missing.exists(), "the refused write creates no file");

	let _ = std::fs::remove_dir_all(&Root);
}
