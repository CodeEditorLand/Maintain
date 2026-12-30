//! # Test::Boundary::Boundary::Facade_Rule_Allows_Barrels_And_Refuses_Cross_Plane: The shared facade rule flags only cross-plane `pub use` lines, allows barrel re-exports and honors the shared exception owner.

/// The shared facade scanner flags only cross-plane `pub use` lines.
#[test]
fn Scan_Flags_Only_Cross_Plane_Pub_Use_Lines() {
	let Text = "pub use State::*;\npub use crate::X;\npub use Runtime::*;\npub use ::Store::Cache::FactScan::Clear;\npub use Hosted::Execution::Capacity::{Background};\nuse crate::Q;\n// pub use Hosted::X in comment\n";

	let Hits = Boundary::Scan::Facades_Of::Fn(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0].0, 4);

	assert_eq!(Hits[1].0, 5);
}

/// The Element audit allows barrel re-exports and allowlisted cross-crate
/// re-exports, and refuses unlisted cross-plane re-exports.
#[test]
fn Elements_Allows_Barrels_And_Exceptions_And_Refuses_Unlisted_Cross_Plane() {
	let Root = crate::Support::Temp_Root::Fn("facades");

	let Air = crate::Support::Write_Element::Fn(&Root, "Air");

	std::fs::create_dir_all(Air.join("Configuration/Source/DecisionPolicy"))
		.expect("create DecisionPolicy");

	std::fs::create_dir_all(Air.join("Configuration/Source/Format/Rule"))
		.expect("create Format/Rule");

	std::fs::create_dir_all(Air.join("FeatureCore/Source"))
		.expect("create FeatureCore/Source");

	std::fs::write(
		Air.join("Configuration/Source/Library.rs"),
		"pub use Local::*;\npub use crate::Other::Thing;\npub use Runtime::*;\n",
	)
	.expect("write barrel Library.rs");

	std::fs::write(
		Air.join("Configuration/Source/DecisionPolicy/Policy.rs"),
		"pub use Hosted::Backoff::Policy::{Operation_Class, Operation_Classes};\n",
	)
	.expect("write allowlisted Policy.rs");

	std::fs::write(
		Air.join("Configuration/Source/DecisionPolicy/Unlisted.rs"),
		"pub use Hosted::File;\n",
	)
	.expect("write unlisted Hosted.rs");

	std::fs::write(
		Air.join("Configuration/Source/Format/Rule/Keys.rs"),
		"pub use Store::*;\n",
	)
	.expect("write wrong-root Keys.rs");

	std::fs::write(
		Air.join("FeatureCore/Source/Model.rs"),
		"pub use Common::Domain::FeatureAvailability::Availability::Availability;\n",
	)
	.expect("write allowlisted Model.rs");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 1);

	let Summary = &Summaries[0];

	assert_eq!(Summary.Facades.len(), 2, "{:?}", Summary.Facades);

	assert!(
		Summary
			.Facades
			.iter()
			.any(|Each| Each.contains("Unlisted.rs:1: pub use Hosted::File;")),
		"{:?}",
		Summary.Facades
	);

	assert!(
		Summary
			.Facades
			.iter()
			.any(|Each| Each.contains("Keys.rs:1: pub use Store::*;")),
		"{:?}",
		Summary.Facades
	);

	assert!(
		!Summary.Facades.iter().any(|Each| Each.contains("Library.rs")),
		"{:?}",
		Summary.Facades
	);

	assert!(
		!Summary.Facades.iter().any(|Each| Each.contains("Policy.rs")),
		"{:?}",
		Summary.Facades
	);

	assert!(
		!Summary.Facades.iter().any(|Each| Each.contains("Model.rs")),
		"{:?}",
		Summary.Facades
	);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let Error = Boundary::Check::Check_Elements::Fn(&Root)
		.expect_err("gate must refuse");

	assert!(Error.contains("Element boundary failure"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// The Maintain report allows barrel re-exports and allowlisted cross-crate
/// re-exports, and refuses unlisted cross-plane re-exports.
#[test]
fn Report_Allows_Barrels_And_Exceptions_And_Refuses_Unlisted_Cross_Plane() {
	let Root = crate::Support::Temp_Root::Fn("report-facades");

	let Maintain = Root.join("Element/Maintain");

	std::fs::create_dir_all(
		Maintain.join("Configuration/Source/DecisionPolicy"),
	)
	.expect("create Maintain source");

	std::fs::write(
		Maintain.join("Cargo.toml"),
		"[package]\nname = \"Maintain\"\nversion = \"0.0.1\"\n",
	)
	.expect("write Maintain Cargo.toml");

	std::fs::write(
		Maintain.join("Configuration/Source/Library.rs"),
		"pub use Local::*;\npub use Runtime::*;\npub use Hosted::File;\n",
	)
	.expect("write Library.rs");

	std::fs::write(
		Maintain.join("Configuration/Source/DecisionPolicy/Policy.rs"),
		"pub use Hosted::Backoff::Policy::{Operation_Class, Operation_Classes};\n",
	)
	.expect("write Policy.rs");

	std::fs::write(
		Maintain.join("Configuration/Source/DecisionPolicy/Unlisted.rs"),
		"pub use ::Store::Cache::FactScan::Clear;\n",
	)
	.expect("write Unlisted.rs");

	let Summary = Boundary::Report::Fn(&Root).expect("report");

	assert_eq!(Summary.Facades.len(), 2, "{:?}", Summary.Facades);

	assert!(
		Summary
			.Facades
			.iter()
			.any(|Each| Each.contains("Library.rs:3: pub use Hosted::File;")),
		"{:?}",
		Summary.Facades
	);

	assert!(
		Summary.Facades.iter().any(|Each| {
			Each.contains(
				"Unlisted.rs:1: pub use ::Store::Cache::FactScan::Clear;",
			)
		}),
		"{:?}",
		Summary.Facades
	);

	assert!(
		!Summary.Facades.iter().any(|Each| Each.contains("Policy.rs")),
		"{:?}",
		Summary.Facades
	);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
