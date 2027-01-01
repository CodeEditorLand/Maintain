//! # Test::Documentation::Documentation::Verify::VerifyPoolInheritsBypass: VerifyPoolInheritsBypass

#[test]
fn VerifyPoolInheritsBypass() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-verify-pool-bypass");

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

	assert!(!Incremental::Probe(&At, &Identity, Verify::Stage, "scratch").Is_Hit());

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		Verify::Fn(&At, std::slice::from_ref(&Target)).expect("verify under bypass");
	}

	assert!(!Incremental::Probe(&At, &Identity, Verify::Stage, "scratch").Is_Hit());

	let Bypass_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("bypass verify record");

	assert_eq!(Bypass_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

	assert_eq!(Bypass_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cache_Disabled);

	assert!(Bypass_Record.Success);

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("verify outside bypass");

	assert!(Incremental::Probe(&At, &Identity, Verify::Stage, "scratch").Is_Hit());

	let Normal_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("normal verify record");

	assert_eq!(Normal_Record.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Normal_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

	assert!(Normal_Record.Success);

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

use LibraryMaintain::Documentation::Verify;

use LibraryMaintain::Validate::Incremental;
