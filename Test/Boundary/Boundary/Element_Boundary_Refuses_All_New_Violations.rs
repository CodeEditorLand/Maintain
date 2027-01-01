//! # Test::Boundary::Boundary::Element_Boundary_Refuses_All_New_Violations: The Element scan refuses forbidden files, Cargo/npm dependencies and cross-plane facades

/// The Element scan refuses forbidden files, Cargo/npm dependencies and
/// cross-plane facades; barrel re-exports are allowed.
#[test]
fn Element_Boundary_Refuses_All_New_Violations() {

	let Root = crate::Support::Temp_Root::Fn("violations");

	let Air = crate::Support::Write_Element::Fn(&Root, "Air");

	std::fs::create_dir_all(Air.join("Configuration/Generated"))
		.expect("create Generated");

	std::fs::write(
		Air.join("Cargo.toml"),

		"[package]\nname = \"Air\"\nversion = \"0.0.1\"\n\n[dependencies]\nWater = { workspace = true }\n",
	)
	.expect("write Cargo.toml");

	let Padding = "x".repeat(200_000);

	std::fs::write(
		Air.join("package.json"),

		format!(
			r#"{{
			"pad": "{Padding}",
			"dependencies": {{ "@codeeditorland/water": "0.0.1" }},
			"devDependencies": {{ "@codeeditorland/researchkeys": "0.0.1" }}
		}}"#
		),
	)
	.expect("write package.json");

	std::fs::write(
		Air.join("Configuration/Source/Library.rs"),

		format!(
			"pub use Hosted::File;\npub use Local::*;\npub use crate::Other::Thing;\n// {Padding}\n"
		),
	)
	.expect("write Library.rs");

	std::fs::write(Air.join("Configuration/Generated/Keys.json"), "[]\n")
		.expect("write Keys.json");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 1);

	let Summary = &Summaries[0];

	assert!(
		Summary.Forbidden_Files.iter().any(|Each| Each.ends_with("Keys.json")),

		"{:?}",

		Summary.Forbidden_Files
	);

	assert!(
		Summary
			.Forbidden_Deps
			.iter()
			.any(|Each| Each == "[dependencies]:Water"),

		"{:?}",

		Summary.Forbidden_Deps
	);

	assert!(
		Summary
			.Forbidden_Packages
			.iter()
			.any(|Each| Each == "dependencies:@codeeditorland/water"),

		"{:?}",

		Summary.Forbidden_Packages
	);

	assert!(
		Summary
			.Forbidden_Packages
			.iter()
			.any(|Each| Each == "devDependencies:@codeeditorland/researchkeys"),

		"{:?}",

		Summary.Forbidden_Packages
	);

	assert!(
		Summary
			.Facades
			.iter()
			.any(|Each| Each.contains("Library.rs:1: pub use Hosted::File;")),

		"{:?}",

		Summary.Facades
	);

	assert_eq!(Summary.Facades.len(), 1, "{:?}", Summary.Facades);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let Error = Boundary::Check::Check_Elements::Fn(&Root)
		.expect_err("gate must refuse");

	assert!(Error.contains("Element boundary failure"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

use ::Boundary;
