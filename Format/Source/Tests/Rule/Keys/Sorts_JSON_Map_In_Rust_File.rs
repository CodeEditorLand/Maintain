//! # Format::Tests::Rule::Keys::Sorts_JSON_Map_In_Rust_File: Assert the Rust key sort rewrites one json! map once and leaves it unchanged afterwards.

/// Assert the Rust key rule writes the transformed source once and reports the
/// second pass unchanged.
#[test]
fn Sorts_JSON_Map_In_Rust_File() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Keys-Rust-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	let At = Root.join("Source").join("Map.rs");

	std::fs::create_dir_all(At.parent().expect("the fixture parent"))
		.expect("the fixture directory is created");

	let Original = "fn F() {\n\tlet X = json!({\n\t\t\"b\": 1,\n\t\t\"a\": 2\n\t});\n}\n";

	std::fs::write(&At, Original).expect("the fixture file is written");

	let Target = crate::Target::Struct {
		Path: At.clone(),
		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Expected = crate::Rule::Keys::Transform::Fn(Original, &At);

	assert_ne!(
		Expected, Original,
		"the fixture json! keys are out of order"
	);

	let Changed = crate::Rule::Keys::Rust::Fn(&Target)
		.expect("the Rust key rule reads the file");

	assert!(Changed.Changed && !Changed.Skipped);

	assert_eq!(
		std::fs::read_to_string(&At).expect("the rewritten file is read"),
		Expected
	);

	let Again = crate::Rule::Keys::Rust::Fn(&Target)
		.expect("the sorted file is read again");

	assert!(!Again.Changed && !Again.Skipped, "a sorted file is unchanged");

	let _ = std::fs::remove_dir_all(&Root);
}
