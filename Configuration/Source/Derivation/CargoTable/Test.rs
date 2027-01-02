//! # Derivation::CargoTable::Test: typed Cargo table fixtures, workspace facts and projection freshness

use std::path::{Path, PathBuf};

use super::{Generate, Projection, Table};

fn Land_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.and_then(|Each| Each.parent())
		.expect("Land root above Element/Maintain")
		.to_path_buf()
}

fn Scratch(Label: &str) -> PathBuf {
	static NEXT: std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	let Dir = std::env::temp_dir().join(format!(
		"land-cargo-table-{Label}-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(&Dir).expect("scratch root");

	Dir
}

#[test]
fn Table_Matches_Workspace_Cargo_Metadata() {
	let Root = Land_Root();

	let First = Table::Fn(&Root).expect("cargo table");

	let Second = Table::Fn(&Root).expect("cargo table again");

	assert_eq!(First, Second, "table derivation is deterministic");

	assert_eq!(First.Digest(), Second.Digest());

	assert!(First.Crates.iter().all(|Each| !Each.Name.is_empty()));

	assert!(First
		.Crates
		.iter()
		.all(|Each| !Each.Relative_Dir.is_empty() && !Each.Relative_Dir.starts_with('/')));

	let Mountain = First.Crate("Mountain").expect("Mountain crate");

	let Default = First.Default_Enables("Mountain");

	assert!(
		Default.iter().any(|Each| *Each == "FeatureCore"),
		"Mountain default enables FeatureCore: {Default:?}"
	);

	let Core = First
		.Feature("Mountain", "FeatureCore")
		.expect("FeatureCore declared");

	for Gate in [
		"RouteServer",
		"RouteWindow",
		"RouteEmbedded",
		"RouteIPC",
		"RouteCocoon",
	] {
		assert!(
			Core.Enables.iter().any(|Each| Each == Gate),
			"FeatureCore enables {Gate}"
		);

		assert!(
			First.Feature("Mountain", Gate).is_some(),
			"route feature {Gate} declared"
		);
	}

	assert!(Mountain.Features.iter().any(|Each| Each.Name == "ReactorBackend"));

	let Tests: Vec<&str> = First
		.Test_Targets_Of("Mountain")
		.into_iter()
		.map(|Each| Each.Name.as_str())
		.collect();

	assert!(Tests.contains(&"FeatureGates"), "{Tests:?}");

	assert!(Tests.contains(&"RouteCoreParity"), "{Tests:?}");

	assert!(First
		.Test_Targets()
		.iter()
		.any(|(Crate, Each)| *Crate == "Mountain" && Each.Name == "FeatureGates"));

	assert!(!First.JSON().expect("json").is_empty());
}

#[test]
fn Table_Fixture_Preserves_Declaration_Order_Targets_And_Negatives() {
	let Root = Scratch("fixture");

	let Crate_Dir = Root.join("Element/Demo");

	std::fs::create_dir_all(Crate_Dir.join("Source")).expect("source dir");

	std::fs::create_dir_all(Crate_Dir.join("Test")).expect("test dir");

	std::fs::write(Crate_Dir.join("Source/Library.rs"), "pub fn Fn() {}").expect("lib");

	std::fs::write(Crate_Dir.join("Test/Demo.rs"), "#[test] fn Fn() {}").expect("test");

	let Manifest = [
		"[package]",
		"name = \"Demo\"",
		"version = \"0.0.0\"",
		"",
		"[lib]",
		"path = \"Source/Library.rs\"",
		"",
		"[[test]]",
		"name = \"Demo\"",
		"path = \"Test/Demo.rs\"",
		"",
		"[features]",
		"zeta = [\"alpha\"]",
		"alpha = []",
		"default = [\"zeta\"]",
	].join("\n");

	std::fs::write(Crate_Dir.join("Cargo.toml"), &Manifest).expect("manifest");

	let Table = Table::Fn(&Root).expect("fixture table");

	assert_eq!(Table.Crates.len(), 1);

	let Demo = &Table.Crates[0];

	assert_eq!(Demo.Name, "Demo");

	assert_eq!(Demo.Relative_Dir, "Element/Demo");

	let Order: Vec<&str> = Demo.Features.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Order, vec!["zeta", "alpha", "default"]);

	assert!(Table.Feature("Demo", "zeta").expect("zeta").Default);

	assert!(!Table.Feature("Demo", "alpha").expect("alpha").Default);

	assert_eq!(Table.Default_Enables("Demo"), vec!["zeta"]);

	assert_eq!(
		Table.Feature("Demo", "zeta").expect("zeta").Enables,
		vec![String::from("alpha")]
	);

	assert_eq!(Table.Test_Targets_Of("Demo").len(), 1);

	assert_eq!(Table.Test_Targets_Of("Demo")[0].Kind, "Test");

	assert_eq!(Table.Test_Targets_Of("Demo")[0].Path, "Test/Demo.rs");

	assert!(Table.Targets_Of("Demo").iter().any(|Each| Each.Kind == "Lib"));

	let Digest = Table.Digest();

	std::fs::write(
		Crate_Dir.join("Cargo.toml"),
		Manifest.replace("alpha = []", "alpha = []\nbeta = []"),
	)
	.expect("updated manifest");

	let Changed = Table::Fn(&Root).expect("changed table");

	assert_ne!(Digest, Changed.Digest());

	assert!(Changed.Feature("Demo", "beta").is_some());

	std::fs::write(Crate_Dir.join("Cargo.toml"), "[package\nname = ").expect("bad manifest");

	let Error = Table::Fn(&Root).expect_err("malformed manifest refused");

	assert!(
		Error.contains("parse") && Error.contains("Element/Demo/Cargo.toml"),
		"{Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Generate_Emits_Typed_Projection_And_Generated_Projection_Is_Current() {
	let Root = Land_Root();

	let Table = Table::Fn(&Root).expect("cargo table");

	let Text = Generate::Fn(&Root).expect("generated projection");

	assert!(Text.contains("pub const Crates: &[Crate] = &["));

	assert!(Text.contains("pub struct Feature"));

	assert!(Text.contains("pub struct Target"));

	assert!(Text.contains("\"Mountain\""));

	let Committed = std::fs::read_to_string(Root.join(Projection))
		.expect("generated Cargo table projection exists");

	assert!(Committed.starts_with("// Generated by Maintain Derivation::CargoTable;"));

	for Each in &Table.Crates {
		assert!(
			Committed.contains(&format!("Name: \"{}\"", Each.Name)),
			"projection is missing crate {}",
			Each.Name
		);
	}

	for Each in Table.Features_Of("Mountain") {
		let Enables: Vec<String> =
			Each.Enables.iter().map(|Row| format!("\"{Row}\"")).collect();

		let Row = format!(
			"Feature {{ Name: \"{}\", Default: {}, Enables: &[{}] }},",
			Each.Name, Each.Default, Enables.join(", ")
		);

		assert!(Committed.contains(&Row), "projection is missing feature row {Row}");
	}

	for Each in Table.Test_Targets_Of("Mountain") {
		let Row = format!(
			"Target {{ Name: \"{}\", Kind: \"{}\", Path: \"{}\" }},",
			Each.Name, Each.Kind, Each.Path
		);

		assert!(Committed.contains(&Row), "projection is missing target row {Row}");
	}
}
