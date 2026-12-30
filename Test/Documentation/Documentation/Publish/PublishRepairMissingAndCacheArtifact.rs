//! # Test::Documentation::Documentation::Publish::PublishRepairMissingAndCacheArtifact: PublishRepairMissingAndCacheArtifact

#[test]
fn Fn() {
	let _Serial = crate::Support::Land::Serial();

	let At = crate::Support::Scratch::Fn("documentation-publish-repair-missing");

	let _Environment = crate::Support::Land::Isolate(&At);

	Hosted::Stage::Reset();

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target = Scope::Struct { Name:"scratch".to_string(), Directory:At.clone() };

	let Original = "<p>original</p>";

	fs::write(Doc.join("index.html"), Original).expect("index");

	let Manifest = Publish::Manifest::Fn(&At, &Target).expect("manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	fs::remove_file(Doc.join("index.html")).expect("remove index");

	let Missing = Publish::Verify::Fn(&At, &Target, None).expect_err("missing index");

	assert_eq!(Missing, "index.html missing from publish manifest");

	let Restored = Original.to_string();

	let Repaired = Publish::Repair::Fn(
		&At,
		&Target,
		move |Root:&Path, Target:&Scope::Struct| -> Type<Render::Outcome::Struct> {
			let Doc = Target.Directory.join(Tree::Path).join("doc");

			fs::write(Doc.join("index.html"), &Restored).expect("restore index");

			Header::Fn(Root, &Target.Directory).expect("restore policy");

			Ok(Render::Outcome::Struct {
				Name:Target.Name.clone(),

				Code:0,

				Stdout:String::new(),

				Stderr:String::new(),

				Cache:Hosted::Stage::Cache_Status::Uncached,

				Why:Hosted::Stage::Why_Rebuilt::Always_Run,

				Input_Digest:String::new(),

				Output_Digest:None,

				Changed:false,
			})
		},
	)
	.expect("repair missing index");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected = Publish::Cache::Expected(&At, "scratch").expect("expected");

	Publish::Verify::Fn(&At, &Target, Some(&Expected)).expect("verify restored");

	let Artifact = Doc.join("debug").join("cache.bin");

	fs::create_dir_all(Artifact.parent().expect("debug parent")).expect("debug dir");

	fs::write(&Artifact, "cache").expect("artifact");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	let Extra = Publish::Repair::Fn(
		&At,
		&Target,
		|_Root:&Path, _Target:&Scope::Struct| -> Type<Render::Outcome::Struct> {
			panic!("extra cache artifact must not rebuild")
		},
	)
	.expect("repair cache artifact");

	assert!(Extra.Repaired);

	assert!(!Extra.Recorded);

	assert!(Extra.Success);

	assert!(!Artifact.exists());

	Publish::Verify::Fn(&At, &Target, Some(&Expected)).expect("verify artifact removed");

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::Result::Type;

use LibraryMaintain::Documentation::{Header, Publish, Render, Scope, Tree};
