//! # Test::Documentation::Documentation::Publish::PublishRepairSharedMetadataFailure: PublishRepairSharedMetadataFailure

#[test]
fn PublishRepairSharedMetadataFailure() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-shared-failure");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Directory = At.join("Element").join("Alpha");

	fs::create_dir_all(Directory.join("Configuration/Source")).expect("source");

	fs::create_dir_all(Directory.join(Tree::Path).join("doc")).expect("doc");

	fs::write(
		Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("manifest");

	fs::write(
		Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() {}\n",
	)
	.expect("lib");

	let Target = Scope::Struct { Name: "Alpha".to_string(), Directory };

	Header::Fn(&At, &Target.Directory).expect("policy");

	fs::write(
		Target.Directory.join(Tree::Path).join("doc").join("index.html"),
		"<p>alpha</p>",
	)
	.expect("index");

	assert!(!Crate::Shared_Complete(&Target));

	let Incomplete =
		Publish::Manifest::Fn(&At, &Target).expect("incomplete manifest");

	assert!(Publish::Cache::Record(&At, &Incomplete));

	let Failed = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Ok(Render::Outcome::Struct {
				Name: "Alpha".to_string(),

				Code: 3,

				Stdout: String::new(),

				Stderr: "failed".to_string(),

				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest: String::new(),

				Output_Digest: None,

				Changed: false,
			})
		},
	)
	.expect("shared failure outcome");

	assert!(!Failed.Repaired);

	assert!(!Failed.Recorded);

	assert!(!Failed.Success);

	assert_eq!(Failed.Reason, "shared metadata rebuild exited 3");

	assert!(!Crate::Shared_Complete(&Target));

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	let Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Alpha")
		.expect("shared failure record");

	assert_eq!(Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert!(!Record.Success);

	assert!(
		Publish::Cache::Expected(&At, "Alpha")
			.is_some_and(|Each| Each.Cache_Key == Incomplete.Cache_Key)
	);

	let Unchanged = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Ok(Render::Outcome::Struct {
				Name: "Alpha".to_string(),

				Code: 0,

				Stdout: String::new(),

				Stderr: String::new(),

				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest: String::new(),

				Output_Digest: None,

				Changed: false,
			})
		},
	);

	assert!(Unchanged.is_err());

	assert!(!Crate::Shared_Complete(&Target));

	let Errored = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Err(Enum::Refused("builder failed".to_string()))
		},
	);

	assert!(Errored.is_err());

	assert!(!Crate::Shared_Complete(&Target));

	assert!(
		Publish::Cache::Expected(&At, "Alpha")
			.is_some_and(|Each| Each.Cache_Key == Incomplete.Cache_Key)
	);

	let Pruned = Publish::Gc::Fn(&At, &[]);

	assert_eq!(Pruned.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Restored = Publish::Repair::Fn(
		&At,
		&Target,
		|Root: &Path,
		 Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			let Doc = Target.Directory.join(Tree::Path).join("doc");

			fs::write(
				Doc.join("crates.js"),
				"window.ALL_CRATES = [{\"c\":\"LibraryAlpha\"}];",
			)
			.expect("crates");

			fs::write(
				Doc.join("src-files.js"),
				"createSource_PagesSidebar([[\"LibraryAlpha\",[]]]);",
			)
			.expect("sources");

			fs::create_dir_all(Doc.join("search.index")).expect("search");

			fs::write(Doc.join("search.index/root.js"), "// LibraryAlpha")
				.expect("search root");

			fs::create_dir_all(Doc.join("static.files")).expect("static");

			fs::write(Doc.join("static.files/rustdoc.css"), "/* css */")
				.expect("static css");

			Header::Fn(Root, &Target.Directory).expect("policy");

			Ok(Render::Outcome::Struct {
				Name: "Alpha".to_string(),

				Code: 0,

				Stdout: String::new(),

				Stderr: String::new(),

				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest: String::new(),

				Output_Digest: None,

				Changed: false,
			})
		},
	)
	.expect("cold shared repair");

	assert!(Restored.Repaired);

	assert!(Restored.Recorded);

	assert!(Restored.Success);

	assert_eq!(Restored.Reason, "rebuilt incomplete shared metadata");

	assert!(Crate::Shared_Complete(&Target));

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("alpha verified after cold shared repair");

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use LibraryMaintain::Documentation::{Publish, Render, Render::Crate};
use ::DocumentationCore::{Header, Scope, Tree};
