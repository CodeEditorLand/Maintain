//! # LibraryMaintain::Test::Boundary: the Maintain plane boundary test
//!
//! ## Contract
//!
//! - `Boundary::Check` passes on the Maintain tree with no forbidden
//!   references, files, dependencies or `pub use` facades.
//! - `Boundary::Scan_Text` reports a forbidden token in a code line and ignores
//!   one in a `//` comment.
//! - `Boundary::Deps_Of` and `Boundary::Package_Deps_Of` report only forbidden
//!   Cargo and npm dependencies.
//! - `Boundary::Elements` audits every Element for its README declaration,
//!   forbidden references, files, `Cargo.toml`/`package.json` dependencies,
//!   `pub use` facades and `.Water_Emit.json` manifests;
//!   `Boundary::Check_Elements` passes on the current tree.
//! - Synthetic Element trees prove the file-presence, package dependency,
//!   facade and manifest checks refuse violations.
//! - `Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree`: Mountain's
//!   `.Water_Emit.json` is read from `Configuration/Generated/Water`; a stray
//!   manifest in the bare `Configuration/Generated` root is not Mountain's.
//! - The 12 product Elements without an Element-local `Test/Boundary.*` are
//!   pinned by the shared `Boundary::Elements` audit.
//! - `Verification_Debt_Notes_Are_Recorded` reads the Water, Wind and Maintain
//!   READMEs and requires each to keep its `Verification debt:` note.
//!
//! ## Limits
//!
//! - Proves the boundary on the current checkout; it does not enumerate every
//!   possible forbidden artifact.
//! - Nothing at this level: a failing boundary or missed token fails the test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;

/// The Land workspace root above this Maintain crate.
fn Land_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.and_then(Path::parent)
		.expect("Maintain lives under Land/Element")
		.to_path_buf()
}

/// A unique temporary Land root for one synthetic Element test.
fn Temp_Root(Tag:&str) -> PathBuf {
	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Root = std::env::temp_dir().join(format!(
		"Maintain-Boundary-{Tag}-{}-{Stamp}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("create temp root");

	Root
}

/// Write a minimal declared Element tree and return its directory.
fn Write_Element(Root:&Path, Name:&str) -> PathBuf {
	let Element = Root.join("Element").join(Name);

	std::fs::create_dir_all(Element.join("Configuration/Source"))
		.expect("create Element source");

	std::fs::write(
		Element.join("README.md"),
		format!(
			"# {Name}\n\n**Plane / Owner** - Product plane, owner `{Name}`.\n"
		),
	)
	.expect("write README");

	std::fs::write(
		Element.join("Cargo.toml"),
		format!("[package]\nname = \"{Name}\"\nversion = \"0.0.1\"\n"),
	)
	.expect("write Cargo.toml");

	Element
}

/// The Maintain boundary gate passes on the current tree.
#[test]
fn Maintain_Boundary_Passes() {
	assert!(
		Boundary::Check(&Land_Root())
			.expect("boundary gate")
			.contains("plane Maintenance owner Maintain")
	);
}

/// The cross-Element boundary audit passes on the current tree.
#[test]
fn All_Elements_Declare_Boundary() {
	let Root = Land_Root();

	let Detail = Boundary::Check_Elements(&Root).expect("elements boundary");

	assert!(Detail.contains("16 Elements audited"), "{Detail}");
}

/// The twelve product Elements without local boundary tests are covered by
/// the shared Element audit.
#[test]
fn All_Twelve_Product_Elements_Share_Boundary_Coverage() {
	let Root = Land_Root();

	let Summaries = Boundary::Elements(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 16, "all Elements audited");

	for Name in [
		"Air", "Cache", "Common", "Echo", "Grove", "Mist", "Rest", "SideCar",
		"Sky", "Vine", "Wind", "Worker",
	] {
		let Each = Summaries
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("missing Element {Name}"));

		assert!(Each.Passed(), "{}", Each.Detail());
	}
}

/// A forbidden token is a hit in code and ignored in a comment.
#[test]
fn Scan_Text_Refuses_Code_And_Skips_Comments() {
	let Hits = Boundary::Scan_Text("// Keys.json\nlet Path = \"Keys.json\";\n");

	assert_eq!(Hits.len(), 1);

	assert_eq!(Hits[0].0, 2);
}

/// Cargo dependency scan reports only forbidden crates.
#[test]
fn Deps_Of_Reports_Only_Forbidden_Dependencies() {
	assert_eq!(
		Boundary::Deps_Of(
			"[package]\nname = \"Air\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nKeys = { workspace = true }\n\n[dev-dependencies]\nDriver = { workspace = true }\n"
		),
		vec![
			"[dependencies]:Water".to_string(),
			"[build-dependencies]:Keys".to_string(),
			"[dev-dependencies]:Driver".to_string(),
		]
	);
}

/// npm dependency scan reports only forbidden packages.
#[test]
fn Package_Deps_Of_Reports_Only_Forbidden_Packages() {
	assert_eq!(
		Boundary::Package_Deps_Of(
			r#"{
		"dependencies": {
			"@codeeditorland/common": "0.0.1",
			"@codeeditorland/water": "0.0.1"
		},
		"devDependencies": {
			"@codeeditorland/researchkeys": "0.0.1",
			"typescript": "7.0.2"
		},
		"peerDependencies": {
			"keys": "0.0.1"
		},
		"optionalDependencies": {
			"driver-tools": "0.0.1"
		}
	}"#
		),
		vec![
			"dependencies:@codeeditorland/water".to_string(),
			"devDependencies:@codeeditorland/researchkeys".to_string(),
			"optionalDependencies:driver-tools".to_string(),
			"peerDependencies:keys".to_string(),
		]
	);
}

/// The Element scan refuses forbidden files, Cargo/npm dependencies, facades
/// and missing generated manifests.
#[test]
fn Element_Boundary_Refuses_All_New_Violations() {
	let Root = Temp_Root("violations");

	let Air = Write_Element(&Root, "Air");

	std::fs::create_dir_all(Air.join("Configuration/Generated"))
		.expect("create Generated");

	std::fs::write(
		Air.join("Cargo.toml"),

		"[package]\nname = \"Air\"\nversion = \"0.0.1\"\n\n[dependencies]\nWater = { workspace = true }\n",
	)
	.expect("write Cargo.toml");

	std::fs::write(
		Air.join("package.json"),
		r#"{
			"dependencies": { "@codeeditorland/water": "0.0.1" },
			"devDependencies": { "@codeeditorland/researchkeys": "0.0.1" }
		}"#,
	)
	.expect("write package.json");

	std::fs::write(
		Air.join("Configuration/Source/Library.rs"),
		"pub use Hosted::File;\n",
	)
	.expect("write Library.rs");

	std::fs::write(Air.join("Configuration/Generated/Keys.json"), "[]\n")
		.expect("write Keys.json");

	let Summaries = Boundary::Elements(&Root).expect("elements audit");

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

	assert!(
		Summary
			.Manifests
			.iter()
			.any(|Each| Each.contains("missing .Water_Emit.json")),
		"{:?}",
		Summary.Manifests
	);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let Error = Boundary::Check_Elements(&Root).expect_err("gate must refuse");

	assert!(Error.contains("Element boundary failure"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// The manifest check refuses missing listed files and unlisted generated
/// files, and accepts an exact manifest.
#[test]
fn Manifest_Check_Requires_Listed_Generated_Files() {
	let Root = Temp_Root("manifest");

	let Wind = Write_Element(&Root, "Wind");

	let Generated = Wind.join("Configuration/Generated");

	std::fs::create_dir_all(&Generated).expect("create Generated");

	std::fs::write(Generated.join("Extra.rs"), "//! extra\n")
		.expect("write Extra.rs");

	std::fs::write(
		Generated.join(".Water_Emit.json"),
		"{\"files\":[\"Missing.rs\"]}\n",
	)
	.expect("write manifest");

	let Summaries = Boundary::Elements(&Root).expect("elements audit");

	let Summary = &Summaries[0];

	assert!(
		Summary.Manifests.iter().any(|Each| {
			Each.contains("manifest lists missing file Missing.rs")
		}),
		"{:?}",
		Summary.Manifests
	);

	assert!(
		Summary
			.Manifests
			.iter()
			.any(|Each| Each.contains("unlisted generated file Extra.rs")),
		"{:?}",
		Summary.Manifests
	);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	std::fs::write(
		Generated.join(".Water_Emit.json"),
		"{\"files\":[\"Extra.rs\"]}\n",
	)
	.expect("write exact manifest");

	let Clean = Boundary::Elements(&Root).expect("elements audit");

	assert!(Clean[0].Passed(), "{}", Clean[0].Detail());

	let _ = std::fs::remove_dir_all(&Root);
}

/// Mountain's manifest is audited under its owner-named Water tree, not the
/// bare `Configuration/Generated` root.
#[test]
fn Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree() {
	let Root = Temp_Root("mountain-manifest");

	let Mountain = Write_Element(&Root, "Mountain");

	let Generated = Mountain.join("Configuration/Generated/Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	std::fs::write(Generated.join("Extra.rs"), "//! extra\n")
		.expect("write Extra.rs");

	std::fs::write(
		Generated.join(".Water_Emit.json"),
		"{\"files\":[\"Extra.rs\"]}\n",
	)
	.expect("write manifest");

	let Summaries = Boundary::Elements(&Root).expect("elements audit");

	assert!(Summaries[0].Passed(), "{}", Summaries[0].Detail());

	std::fs::write(
		Mountain.join("Configuration/Generated/.Water_Emit.json"),
		"{\"files\":[\"Missing.rs\"]}\n",
	)
	.expect("write stray manifest");

	let Stray = Boundary::Elements(&Root).expect("elements audit");

	assert!(
		Stray[0].Passed(),
		"a bare Configuration/Generated manifest is not Mountain's: {}",
		Stray[0].Detail()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// The Water, Wind and Maintain READMEs record their verification debt.
#[test]
fn Verification_Debt_Notes_Are_Recorded() {
	let Root = Land_Root();

	for Relative in [
		"Element/Water/README.md",
		"Element/Wind/README.md",
		"Element/Maintain/README.md",
	] {
		let Text = std::fs::read_to_string(Root.join(Relative))
			.unwrap_or_else(|Error| panic!("read {Relative}: {Error}"));

		assert!(
			Text.contains("Verification debt:"),
			"{Relative} must record its verification debt"
		);
	}
}
