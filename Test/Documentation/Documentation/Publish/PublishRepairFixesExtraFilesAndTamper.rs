//! # Test::Documentation::Documentation::Publish::PublishRepairFixesExtraFilesAndTamper: PublishRepairFixesExtraFilesAndTamper

#[test]
fn PublishRepairFixesExtraFilesAndTamper() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-publish-repair");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name: "scratch".to_string(), Directory: At.clone() };

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Original = format!("<p>{}</p>", Active);

	fs::write(Doc.join("index.html"), &Original).expect("index");

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("verify current");

	fs::write(Doc.join("extra.html"), "<p>extra</p>").expect("extra");

	let Repaired_Extra = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("extra-file repair must not rebuild")
		},
	)
	.expect("repair extra");

	assert!(Repaired_Extra.Repaired);

	assert!(!Repaired_Extra.Recorded);

	assert!(Repaired_Extra.Success);

	assert!(!Doc.join("extra.html").exists());

	let Expected = Publish::Cache::Expected(&At, "scratch").expect("expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("publish current after extra repair");

	let Extra_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.scratch")
		.expect("repair record");

	assert_eq!(Extra_Record.Cache, Hosted::Stage::Cache_Status::Repair);

	assert_eq!(
		Extra_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert!(Extra_Record.Success);

	assert!(Extra_Record.Changed);

	fs::write(Doc.join("index.html"), "<p>tampered</p>").expect("tamper index");

	let Restored = Original.clone();

	let Repaired_Changed = Publish::Repair::Fn(
		&At,
		&Target,
		move |Root: &Path,
		      Target: &Scope::Struct|
		      -> Type<Render::Outcome::Struct> {
			fs::write(
				Target
					.Directory
					.join(Tree::Path)
					.join("doc")
					.join("index.html"),
				&Restored,
			)
			.expect("restore index");

			Header::Fn(Root, &Target.Directory).expect("restore policy");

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
	.expect("repair changed");

	assert!(Repaired_Changed.Repaired);

	assert!(Repaired_Changed.Recorded);

	assert!(Repaired_Changed.Success);

	assert_eq!(
		fs::read_to_string(Doc.join("index.html")).expect("index"),
		Original
	);

	let Expected = Publish::Cache::Expected(&At, "scratch").expect("expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected))
		.expect("publish current after tamper repair");

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Publish.scratch")
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.scratch")
		.expect("publish metrics row");

	assert_eq!(Row.Runs, 3);

	assert_eq!(Row.Misses, 1);

	assert_eq!(Row.Repairs, 2);

	assert_eq!(Row.Failed, 0);

	assert!(
		Row.Why
			.iter()
			.any(|Each| Each.Reason == "output-changed" && Each.Count == 2)
	);

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render, Verify};
