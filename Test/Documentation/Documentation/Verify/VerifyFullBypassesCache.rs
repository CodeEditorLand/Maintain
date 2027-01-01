//! # Test::Documentation::Documentation::Verify::VerifyFullBypassesCache: VerifyFullBypassesCache

#[test]
fn VerifyFullBypassesCache() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-verify-full");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name:"scratch".to_string(), Directory:At.clone() };

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("index");

	let Wanted = Policy::Fn(&At).expect("policy text");

	let Identity = Verify::Identity::Fn(&At, &Target, &Active, &Wanted)
		.expect("identity");

	Verify::Full::Fn(&At, std::slice::from_ref(&Target)).expect("full current");

	assert!(!Incremental::Probe(&At, &Identity, Verify::Stage, "scratch").Is_Hit());

	assert!(Publish::Cache::Expected(&At, "scratch").is_none());

	let Full_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("full verify record");

	assert_eq!(Full_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(Full_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Always_Run);

	assert!(Full_Record.Success);

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("cached current");

	assert!(Incremental::Probe(&At, &Identity, Verify::Stage, "scratch").Is_Hit());

	assert!(Publish::Cache::Expected(&At, "scratch").is_some());

	fs::write(Doc.join("index.html"), "<p>stale</p>").expect("stale index");

	assert!(Verify::Full::Fn(&At, std::slice::from_ref(&Target)).is_err());

	let Failed = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("failed full record");

	assert_eq!(Failed.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(Failed.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Always_Run);

	assert!(!Failed.Success);

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("restore index");

	fs::write(Doc.join("_headers"), "/*\n  stale\n").expect("stale policy");

	assert!(Verify::Full::Fn(&At, std::slice::from_ref(&Target)).is_err());

	Header::Fn(&At, &At).expect("restore policy");

	Verify::Full::Fn(&At, std::slice::from_ref(&Target)).expect("full current restored");

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
};

use ::DocumentationCore::{
	Header,
	Policy,
	Scope,
	Tree,
};

use LibraryMaintain::Documentation::{
	Publish,
	Verify,
};

use LibraryMaintain::Validate::Incremental;
