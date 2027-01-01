//! # Test::Documentation::Documentation::Publish::PublishRepairSharedMetadata: PublishRepairSharedMetadata

#[test]
fn PublishRepairSharedMetadata() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-shared-repair");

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

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	Header::Fn(&At, &Target.Directory).expect("policy");

	let Doc = Target.Directory.join(Tree::Path).join("doc");

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("index");

	assert!(!Crate::Shared_Complete(&Target));

	let Incomplete = Publish::Verify::Fn(&At, &Target, None)
		.expect_err("incomplete shared metadata");

	assert_eq!(Incomplete, "shared rustdoc metadata incomplete");

	let Incomplete_Manifest =
		Publish::Manifest::Fn(&At, &Target).expect("incomplete manifest");

	assert!(Publish::Cache::Record(&At, &Incomplete_Manifest));

	assert!(Verify::Full::Fn(&At, std::slice::from_ref(&Target)).is_err());

	let Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: At.clone(),
	};

	Render::Aggregate::Build(&At, &Aggregate, &Active).expect("aggregate");

	let Aggregate_Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("aggregate manifest");

	assert!(Publish::Cache::Record(&At, &Aggregate_Manifest));

	let Cross =
		Publish::Cross::Fn(&At).expect("cross incomplete shared metadata");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == "Alpha"
			&& Each.Cause == "shared rustdoc metadata incomplete"
	}));

	let Restored = Active.clone();

	let Repaired = Publish::Repair::Fn(
		&At,
		&Target,
		move |Root: &Path,
		      Target: &Scope::Struct|
		      -> Type<Render::Outcome::Struct> {
			let Doc = Target.Directory.join(Tree::Path).join("doc");

			fs::create_dir_all(&Doc).expect("doc");

			fs::write(Doc.join("index.html"), format!("<p>{}</p>", Restored))
				.expect("index");

			fs::write(
				Doc.join("crates.js"),
				"window.ALL_CRATES = [{\"c\":\"LibraryAlpha\"}];",
			)
			.expect("crates");

			fs::write(
				Doc.join("src-files.js"),
				"createSrcSidebar([[\"LibraryAlpha\",[]]]);",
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
				Name: Target.Name.clone(),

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
	.expect("repair shared metadata");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	assert_eq!(Repaired.Reason, "rebuilt incomplete shared metadata");

	assert!(Crate::Shared_Complete(&Target));

	let Expected = Publish::Cache::Expected(&At, "Alpha").expect("expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("publish current");

	let Cross =
		Publish::Cross::Fn(&At).expect("cross repaired shared metadata");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 2);

	let Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Alpha")
		.expect("repair record");

	assert_eq!(Record.Cache, Hosted::Stage::Cache_Status::Repair);

	assert_eq!(Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Output_Changed);

	assert!(Record.Success);

	let Second = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current shared metadata must not rebuild")
		},
	)
	.expect("current repair");

	assert!(!Second.Repaired);

	assert!(Second.Success);

	let Pruned = Publish::Gc::Fn(&At, &["aggregate".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Re_Recorded = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair alpha re-record");

	assert!(!Re_Recorded.Repaired);

	assert!(Re_Recorded.Recorded);

	assert!(Re_Recorded.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha re-recorded");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("alpha verified after re-record");

	let Cross = Publish::Cross::Fn(&At).expect("cross after alpha re-record");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 2);

	let Headers_Path =
		Target.Directory.join(Tree::Path).join("doc").join("_headers");

	fs::remove_file(&Headers_Path).expect("remove alpha headers");

	let Pruned = Publish::Gc::Fn(&At, &["aggregate".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Cold_Headers = Publish::Repair::Fn(
		&At,
		&Target,
		|Root: &Path,
		 Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Header::Fn(Root, &Target.Directory).expect("restore headers");

			Ok(Render::Outcome::Struct {
				Name: Target.Name.clone(),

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
	.expect("cold missing headers repair");

	assert!(Cold_Headers.Repaired);

	assert!(Cold_Headers.Recorded);

	assert!(Cold_Headers.Success);

	assert!(Crate::Shared_Complete(&Target));

	let Expected = Publish::Cache::Expected(&At, "Alpha")
		.expect("alpha cold headers expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("alpha verified after cold header repair");

	let Cross =
		Publish::Cross::Fn(&At).expect("cross after cold header repair");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 2);

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render, Render::Crate, Verify};
