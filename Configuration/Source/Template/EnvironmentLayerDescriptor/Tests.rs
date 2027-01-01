//! # Template::EnvironmentLayerDescriptor::Tests: negative controls for the env-layer descriptor and generated-region markers

use super::{
	Model::{Chunk, Inventory_Layer, Layer, Sample},
	Validate,
};

fn Layer(File: &'static str, Chunks: &'static [Chunk]) -> Layer {
	Layer { File, Chunks, Sample: Sample::Absent }
}

#[test]
fn Environment_Layer_Validate_Accepts_Authored_Descriptor() {
	assert!(Validate::Fn().is_ok(), "the authored descriptor validates");
}

#[test]
fn Environment_Layer_Validate_Refuses_Non_Land_File() {
	let Result = Validate::Check(&[Layer(".env.Other", &[])], &[], &[], &[]);

	assert!(Result.is_err(), "a layer file outside .env.Land* is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Duplicate_File() {
	let Result = Validate::Check(
		&[Layer(".env.Land", &[]), Layer(".env.Land", &[])],
		&[],
		&[],
		&[],
	);

	assert!(Result.is_err(), "a repeated layer file is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Duplicate_Key() {
	let Chunks: &[Chunk] = &[
		Chunk::Entry { Key: "ProductVersion", Value: "1", Active: true },
		Chunk::Entry { Key: "ProductVersion", Value: "2", Active: true },
	];

	let Result = Validate::Check(&[Layer(".env.Land", Chunks)], &[], &[], &[]);

	assert!(
		Result.is_err(),
		"a repeated entry key inside one layer is refused"
	);
}

#[test]
fn Environment_Layer_Validate_Refuses_Invalid_Identifier() {
	let Chunks: &[Chunk] =
		&[Chunk::Entry { Key: "1BadKey", Value: "x", Active: true }];

	let Result = Validate::Check(&[Layer(".env.Land", Chunks)], &[], &[], &[]);

	assert!(Result.is_err(), "an invalid environment identifier is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Multiline_Value() {
	let Chunks: &[Chunk] =
		&[Chunk::Entry { Key: "ProductVersion", Value: "a\nb", Active: true }];

	let Result = Validate::Check(&[Layer(".env.Land", Chunks)], &[], &[], &[]);

	assert!(Result.is_err(), "a multi-line value is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Unclassified_Active_Key() {
	let Chunks: &[Chunk] =
		&[Chunk::Entry { Key: "NotAClassifiedKey", Value: "x", Active: true }];

	let Result = Validate::Check(&[Layer(".env.Land", Chunks)], &[], &[], &[]);

	assert!(Result.is_err(), "an active key outside the vocabulary is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Inventory_Without_Comment() {
	let Result = Validate::Check(
		&[],
		&[Inventory_Layer { Name: "Empty", Comment: "   " }],
		&[],
		&[],
	);

	assert!(
		Result.is_err(),
		"an inventory layer without a comment block is refused"
	);
}

#[test]
fn Environment_Layer_Validate_Refuses_Duplicate_Profile_Alias() {
	let Result =
		Validate::Check(&[], &[], &[("d", "debug"), ("d", "production")], &[]);

	assert!(Result.is_err(), "a duplicate profile alias is refused");
}

#[test]
fn Environment_Layer_Validate_Refuses_Invalid_Environment_Prefix() {
	let Result =
		Validate::Check(&[], &[], &[], &[("Crate", "NoTrailingUnderscore")]);

	assert!(
		Result.is_err(),
		"an environment prefix without trailing underscore is refused"
	);
}

#[test]
fn Generated_Region_Replaces_Body_And_Preserves_Markers() {
	let Source =
		"before\n# <generated:demo>\nold\n# </generated:demo>\nafter\n";

	let Out = Hosted::Text::Region::Fn(Source, "demo", "new\n")
		.expect("region replaces");

	assert_eq!(
		Out,
		"before\n# <generated:demo>\nnew\n# </generated:demo>\nafter\n"
	);
}

#[test]
fn Generated_Region_Refuses_Missing_Opening_Marker() {
	let Source = "# </generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new\n").is_err(),
		"a missing opening marker is refused"
	);
}

#[test]
fn Generated_Region_Refuses_Missing_Closing_Marker() {
	let Source = "# <generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new\n").is_err(),
		"a missing closing marker is refused"
	);
}

#[test]
fn Generated_Region_Refuses_Duplicate_Opening_Marker() {
	let Source =
		"# <generated:demo>\n# <generated:demo>\n# </generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new\n").is_err(),
		"a duplicate opening marker is refused"
	);
}

#[test]
fn Generated_Region_Refuses_Mismatched_Comment_Style() {
	let Source = "# <generated:demo>\n// </generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new\n").is_err(),
		"a mismatched comment style is refused"
	);
}

#[test]
fn Generated_Region_Refuses_Body_Without_Trailing_Newline() {
	let Source = "# <generated:demo>\n# </generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new").is_err(),
		"a non-empty body without a newline is refused"
	);
}

#[test]
fn Generated_Region_Refuses_Closing_Before_Opening() {
	let Source = "# </generated:demo>\n# <generated:demo>\n";

	assert!(
		Hosted::Text::Region::Fn(Source, "demo", "new\n").is_err(),
		"a closing marker before the opening marker is refused"
	);
}
