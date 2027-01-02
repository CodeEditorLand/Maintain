//! # Format::Tests::Rule::Keys::Sorts_TypeScript_Object_In_Script_File: Assert the TypeScript key sort rewrites one object literal once and leaves it unchanged afterwards.

/// Assert the TypeScript key rule uses the shared style transform, writes the
/// object once and reports the second pass unchanged.
#[test]
fn Sorts_TypeScript_Object_In_Script_File() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Keys-TypeScript-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	let At = Root.join("Source").join("Object.ts");

	std::fs::create_dir_all(At.parent().expect("the fixture parent"))
		.expect("the fixture directory is created");

	let Original = "const X = { b: 1, a: 2 };\n";

	std::fs::write(&At, Original).expect("the fixture file is written");

	let Target = crate::Target::Struct {
		Path: At.clone(),
		Kind: crate::Kind::FormatKindEnum::Prettier,
	};

	let Expected =
		Style::Keys::Collect::Transform_TypeScript::Fn(Original, &At);

	assert_ne!(
		Expected, Original,
		"the fixture object keys are out of order"
	);

	let Changed = crate::Rule::Keys::TypeScript::Fn(&Target)
		.expect("the TypeScript key rule reads the file");

	assert!(Changed.Changed && !Changed.Skipped);

	assert_eq!(
		std::fs::read_to_string(&At).expect("the rewritten file is read"),
		Expected
	);

	let Again = crate::Rule::Keys::TypeScript::Fn(&Target)
		.expect("the sorted file is read again");

	assert!(!Again.Changed && !Again.Skipped, "a sorted file is unchanged");

	let _ = std::fs::remove_dir_all(&Root);
}
