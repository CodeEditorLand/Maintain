//! # Test::Documentation::Documentation::Publish::PublishRepairBuilderFailure: PublishRepairBuilderFailure

#[test]
fn PublishRepairBuilderFailure() {
	let _Serial = TestSupport::Serial::Fn();

	let At =
		crate::Support::Scratch::Fn("documentation-publish-repair-failure");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name: "scratch".to_string(), Directory: At.clone() };

	fs::write(Doc.join("index.html"), "<p>original</p>").expect("index");

	let Manifest = Publish::Manifest::Fn(&At, &Target).expect("manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	fs::remove_file(Doc.join("index.html")).expect("remove index");

	let Failed = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			Ok(Render::Outcome::Struct {
				Name: "scratch".to_string(),

				Code: 2,

				Stdout: String::new(),

				Stderr: "build failed".to_string(),

				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest: String::new(),

				Output_Digest: None,

				Changed: false,
			})
		},
	)
	.expect("repair outcome");

	assert!(!Failed.Repaired);

	assert!(!Failed.Recorded);

	assert!(!Failed.Success);

	assert_eq!(Failed.Reason, "build exited 2");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	let Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.scratch")
		.expect("repair failure record");

	assert_eq!(Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert!(!Record.Success);

	assert!(
		Publish::Cache::Expected(&At, "scratch")
			.is_some_and(|Each| Each.Cache_Key == Manifest.Cache_Key)
	);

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

	let Error_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.scratch")
		.expect("repair error record");

	assert_eq!(Error_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert!(!Error_Record.Success);

	assert!(
		Publish::Cache::Expected(&At, "scratch")
			.is_some_and(|Each| Each.Cache_Key == Manifest.Cache_Key)
	);

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
