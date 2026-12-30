//! # Test::Documentation::Documentation::Render::RenderSharedMetadataGc: RenderSharedMetadataGc

#[test]
fn Fn() {
	let _Serial = crate::Support::Land::Serial();

	let At = crate::Support::Land::Fn("documentation-shared-gc");

	let _Environment = crate::Support::Land::Isolate(&At);

	Hosted::Stage::Reset();

	let Alpha_Dir = At.join("Element").join("Alpha");

	fs::create_dir_all(Alpha_Dir.join("Configuration/Source")).expect("alpha source");

	fs::create_dir_all(Alpha_Dir.join("Documentation/Rust/doc")).expect("alpha doc");

	fs::write(
		Alpha_Dir.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("alpha manifest");

	fs::write(
		Alpha_Dir.join("Configuration/Source/Library.rs"),
		"pub fn alpha() {}\n",
	)
	.expect("alpha lib");

	let Alpha = Scope::Struct { Name:"Alpha".to_string(), Directory:Alpha_Dir };

	let Beta = crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n");

	let Gamma = crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n");

	let Alpha_Manager = Crate::Manager(&Alpha);

	let Beta_Manager = Crate::Manager(&Beta);

	for (Manager, Name) in [
		(&Alpha_Manager, "Alpha.LibraryAlpha"),
		(&Alpha_Manager, "Alpha.shared"),
		(&Alpha_Manager, "Alpha.Ghost"),
		(&Beta_Manager, "Beta.shared"),
		(&Beta_Manager, "Beta.Ghost"),
	] {
		let Key = Hosted::Cache::Key::Key::Of(
			"maintain-documentation-crate",
			Name,
			"test-producer",
			"test-source",
		)
		.expect("key");

		Manager
			.Write(&Key, &serde_json::json!({ "test":true }))
			.expect("write marker");
	}

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	Header::Fn(&At, &Gamma.Directory).expect("gamma policy");

	fs::write(
		Gamma.Directory.join(Tree::Path).join("doc").join("index.html"),
		format!("<p>{}</p>", Active),
	)
	.expect("gamma index");

	let Gamma_Manifest = Publish::Manifest::Fn(&At, &Gamma).expect("gamma manifest");

	assert!(Publish::Cache::Record(&At, &Gamma_Manifest));

	let Covered = vec!["Alpha".to_string(), "Beta".to_string()];

	let Outcome = Render::Gc::Fn(&At, &Covered).expect("gc");

	assert_eq!(Outcome.Pruned_Crate_Markers, 2);

	assert_eq!(Outcome.Pruned_Shared_Markers, 1);

	assert_eq!(Outcome.Pruned_Publish_Manifests, 1);

	assert_eq!(Outcome.Pruned_Trees, vec!["Gamma".to_string()]);

	assert_eq!(Outcome.Pruned(), 4);

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	let Alpha_Entries = Alpha_Manager.Entries();

	assert!(Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.LibraryAlpha"));

	assert!(Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.shared"));

	assert!(!Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.Ghost"));

	assert!(Beta_Manager.Entries().is_empty());

	let Records:Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation"))
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Stages:Records,

			..LibraryMaintain::Performance::Metrics::Sample::default()
		},
	);

	let Gc_Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Gc")
		.expect("gc row");

	assert_eq!(Gc_Row.Runs, 1);

	assert_eq!(Gc_Row.Changed, 1);

	let Pruned_Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Gc.Pruned")
		.expect("pruned row");

	assert_eq!(Pruned_Row.Runs, 3);

	let Publish_Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Gc.Pruned")
		.expect("publish pruned row");

	assert_eq!(Publish_Row.Runs, 1);

	let Documentation = Report
		.Documentation
		.as_ref()
		.expect("documentation metrics row");

	assert_eq!(Documentation.Documentation_Gc_Runs, 1);

	assert_eq!(Documentation.Documentation_Gc_Pruned, 3);

	assert_eq!(Documentation.Publish_Gc_Pruned, 1);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Documentation::{Header, Publish, Render, Scope, Tree};
use LibraryMaintain::Documentation::Render::Crate;
