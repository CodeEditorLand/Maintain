//! # Test::Documentation::Documentation::Render::RenderSharedMetadataGc: RenderSharedMetadataGc

#[test]
fn RenderSharedMetadataGc() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-shared-gc");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Alpha_Dir = At.join("Element").join("Alpha");

	fs::create_dir_all(Alpha_Dir.join("Configuration/Source"))
		.expect("alpha source");

	fs::create_dir_all(Alpha_Dir.join("Documentation/Rust/doc"))
		.expect("alpha doc");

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

	let Alpha =
		Scope::Struct { Name: "Alpha".to_string(), Directory: Alpha_Dir };

	let Beta = crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n");

	let Gamma =
		crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n");

	let Alpha_Manager = Crate::Manager(&Alpha);

	let Beta_Manager = Crate::Manager(&Beta);

	let Canonical_Digest = "0".repeat(64);

	for (Manager, Name) in [
		(&Alpha_Manager, "Alpha.LibraryAlpha"),
		(&Alpha_Manager, "Alpha.shared.metadata"),
		(&Alpha_Manager, "Alpha.Ghost"),
		(&Beta_Manager, "Beta.shared.metadata"),
		(&Beta_Manager, "Beta.Ghost"),
	] {
		let Identity = Hosted::Stage::Cache::Identity::New(
			"maintain-documentation-crate",
			Name,
			Crate::Generator,
		)
		.With_Input(&Canonical_Digest)
		.With_Configuration(&Canonical_Digest);

		let Element_Name = match Name.starts_with("Alpha.") {
			true => "Alpha",

			false => "Beta",
		};

		let Suffix = Name
			.strip_prefix(&format!("{Element_Name}."))
			.expect("marker suffix");

		let Doc_Prefix =
			format!("Element/{Element_Name}/Documentation/Rust/doc/");

		let Names: Vec<&str> = match Suffix {
			"shared.metadata" => {
				vec![
					"crates.js",
					"src-files.js",
					"index.html",
					"search.index",
					"static.files",
				]
			},

			Other => vec![Other],
		};

		let Outputs: Vec<Hosted::Stage::Cache::Output> = Names
			.into_iter()
			.map(|Name| {
				Hosted::Stage::Cache::Output {
					At: format!("{Doc_Prefix}{Name}"),
					Digest: "0".repeat(64),
				}
			})
			.collect();

		let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		let Marker = Hosted::Stage::Cache::Marker::New(
			&format!("Maintain.Documentation.Crate.{Name}"),
			&Identity,
			&Output_Digest,
			Outputs,
		);

		let Key = Identity.Key().expect("marker key");

		Manager.Write(&Key, &Marker).expect("write marker");
	}

	for (Manager, Name) in [
		(&Alpha_Manager, "Alpha.LibraryAlpha"),
		(&Alpha_Manager, "Alpha.Ghost"),
		(&Beta_Manager, "Beta.Ghost"),
	] {
		let Key = Hosted::Cache::Key::Key::Of(
			"maintain-documentation-item",
			Name,
			"test-producer",
			"test-source",
		)
		.expect("item key");

		if Name == "Alpha.LibraryAlpha" {
			let Index = Item::Index {
				Schema: Item::Schema.to_string(),

				Tree: "Alpha".to_string(),

				Crate: "LibraryAlpha".to_string(),

				Rows: Vec::new(),
			};

			Manager.Write(&Key, &Index).expect("write valid item marker");
		} else {
			Manager
				.Write(&Key, &serde_json::json!({ "test":true }))
				.expect("write stale item marker");
		}
	}

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	Header::Fn(&At, &Gamma.Directory).expect("gamma policy");

	fs::write(
		Gamma.Directory.join(Tree::Path).join("doc").join("index.html"),
		format!("<p>{}</p>", Active),
	)
	.expect("gamma index");

	let Gamma_Manifest =
		Publish::Manifest::Fn(&At, &Gamma).expect("gamma manifest");

	assert!(Publish::Cache::Record(&At, &Gamma_Manifest));

	let Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: At.clone(),
	};

	Render::Aggregate::Build(&At, &Aggregate, &Active).expect("aggregate");

	let Aggregate_Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("aggregate manifest");

	assert!(Publish::Cache::Record(&At, &Aggregate_Manifest));

	let Covered =
		vec!["Alpha".to_string(), "Beta".to_string(), "aggregate".to_string()];

	let Outcome = Render::Gc::Fn(&At, &Covered).expect("gc");

	assert_eq!(Outcome.Pruned_Crate_Markers, 2);

	assert_eq!(Outcome.Pruned_Item_Markers, 2);

	assert_eq!(Outcome.Pruned_Shared_Markers, 1);

	assert_eq!(Outcome.Pruned_Publish_Manifests, 1);

	assert_eq!(Outcome.Pruned_Trees, vec!["Gamma".to_string()]);

	assert_eq!(Outcome.Pruned(), 6);

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	assert!(Publish::Cache::Expected(&At, "aggregate").is_some());

	let Alpha_Entries = Alpha_Manager.Entries();

	assert!(Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.LibraryAlpha"));

	assert!(
		Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.shared.metadata")
	);

	assert!(Alpha_Entries.iter().any(|Each| {
		Each.Namespace == "maintain-documentation-item"
			&& Each.Name == "Alpha.LibraryAlpha"
	}));

	assert!(!Alpha_Entries.iter().any(|Each| Each.Name == "Alpha.Ghost"));

	assert!(Beta_Manager.Entries().is_empty());

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation"))
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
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

	assert_eq!(Pruned_Row.Runs, 5);

	let Publish_Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Gc.Pruned")
		.expect("publish pruned row");

	assert_eq!(Publish_Row.Runs, 1);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation metrics row");

	assert_eq!(Documentation.Documentation_Gc_Runs, 1);

	assert_eq!(Documentation.Documentation_Gc_Pruned, 5);

	assert_eq!(Documentation.Publish_Gc_Pruned, 1);

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{
	Publish,
	Render,
	Render::{Crate, Item},
};
