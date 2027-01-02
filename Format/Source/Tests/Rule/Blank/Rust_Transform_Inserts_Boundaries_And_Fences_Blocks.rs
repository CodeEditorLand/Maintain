//! # Format::Tests::Rule::Blank::Rust_Transform_Inserts_Boundaries_And_Fences_Blocks: Assert the Rust blank transform separates boundaries and fences attributes and use blocks.

/// Assert a top-level statement boundary earns a blank line, an attribute stays
/// attached to its item and a multiline use block earns no interior blank line.
#[test]
fn Rust_Transform_Inserts_Boundaries_And_Fences_Blocks() {
	let Transform = crate::Rule::Blank::Rust::Transform::Fn;

	assert_eq!(
		Transform("struct A;\nstruct B;\n"),
		"struct A;\n\nstruct B;\n",
		"a top-level statement boundary earns a blank line"
	);

	assert_eq!(
		Transform("#[Attribute]\nstruct A;\nstruct B;\n"),
		"#[Attribute]\nstruct A;\n\nstruct B;\n",
		"an attribute stays attached to the item it decorates"
	);

	assert_eq!(
		Transform("use {\n\tA,\n};\nstruct B;\n"),
		"use {\n\tA,\n};\n\nstruct B;\n",
		"a multiline use block is one statement and earns no interior blank line"
	);
}
