//! # Test::Documentation::Documentation::Run::RunVerifySelectsFull: RunVerifySelectsFull

#[test]
fn RunVerifySelectsFull() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-run-verify");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Element_Dir = At.join("Element").join("Alpha");

	fs::create_dir_all(Element_Dir.join(Tree::Path).join("doc"))
		.expect("element doc directory");

	fs::write(
		Element_Dir.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\n",
	)
	.expect("element manifest");

	Header::Fn(&At, &Element_Dir).expect("policy");

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::write(
		Element_Dir.join(Tree::Path).join("doc").join("index.html"),
		format!("<p>{}</p>", Active),
	)
	.expect("index");

	let Only = vec!["Alpha".to_string()];

	Run::Verify(&At, &Only, true).expect("full verify");

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Full_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.Alpha")
		.expect("full verify record");

	assert_eq!(Full_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(Full_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Always_Run);

	assert!(Full_Record.Success);

	Run::Verify(&At, &Only, false).expect("incremental verify");

	assert!(Publish::Cache::Expected(&At, "Alpha").is_some());

	let Miss_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.Alpha")
		.expect("miss verify record");

	assert_eq!(Miss_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Miss_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	Run::Verify(&At, &Only, false).expect("cached verify");

	let Hit_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.Alpha")
		.expect("hit verify record");

	assert_eq!(Hit_Record.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Hit_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Current);

	Run::Fn(
		&At,
		::DocumentationCore::Verb::Enum::Verify,
		&Only,
		false,
		true,
	)
	.expect("dispatcher full verify");

	let Dispatcher_Full_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.Alpha")
		.expect("dispatcher full verify record");

	assert_eq!(
		Dispatcher_Full_Record.Cache,
		Hosted::Stage::Cache_Status::Uncached
	);

	assert_eq!(
		Dispatcher_Full_Record.Why_Rebuilt,
		Hosted::Stage::Why_Rebuilt::Always_Run
	);

	assert!(Dispatcher_Full_Record.Success);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_some());

	let Pruned = Publish::Gc::Fn(&At, &[]);

	assert_eq!(Pruned.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	Run::Fn(
		&At,
		::DocumentationCore::Verb::Enum::Verify,
		&Only,
		false,
		true,
	)
	.expect("dispatcher full verify no manifest");

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	fs::write(
		Element_Dir.join(Tree::Path).join("doc").join("index.html"),
		format!("<p>{} updated</p>", Active),
	)
	.expect("changed index");

	Run::Fn(
		&At,
		::DocumentationCore::Verb::Enum::Verify,
		&Only,
		false,
		false,
	)
	.expect("dispatcher incremental verify manifest");

	assert!(Publish::Cache::Expected(&At, "Alpha").is_some());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
};

use ::DocumentationCore::{
	Header,
	Tree,
};

use LibraryMaintain::Documentation::{
	Publish,
	Run,
};
