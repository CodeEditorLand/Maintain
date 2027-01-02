//! # Format::Tests::Context::Generated::Refuses_A_Stamp_Past_The_Head_And_A_Non_UTF8_Head: Assert the generated fence reads only the first 8192 bytes and refuses a head that is not text.

/// Assert a stamp past the readable head, a head that is not UTF-8, a
/// directory and a missing path are all refused.
#[test]
fn Refuses_A_Stamp_Past_The_Head_And_A_Non_UTF8_Head() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Generated-Head-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("the temporary fixture directory is created");

	let Deep = Root.join("Deep.rs");

	let mut Text = String::from("// hand written\n");

	Text.push_str(&"x".repeat(9000));

	Text.push_str("\n// generated; do not edit\n");

	std::fs::write(&Deep, Text.as_bytes())
		.expect("the deep fixture file is written");

	assert!(
		!crate::Context::Generated::Fn(&Deep),
		"a stamp past the first 8192 bytes is not claimed"
	);

	let Invalid = Root.join("Invalid.rs");

	let mut Bytes = b"// generated; do not edit\n".to_vec();

	Bytes.push(0xFF);

	std::fs::write(&Invalid, &Bytes).expect("the non-text fixture file is written");

	assert!(
		!crate::Context::Generated::Fn(&Invalid),
		"a head that is not UTF-8 is not claimed"
	);

	assert!(
		!crate::Context::Generated::Fn(&Root),
		"a directory is not a file"
	);

	assert!(
		!crate::Context::Generated::Fn(&Root.join("Absent.rs")),
		"a missing file is not claimed"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
