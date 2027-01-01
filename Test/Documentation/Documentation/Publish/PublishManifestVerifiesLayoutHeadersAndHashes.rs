//! # Test::Documentation::Documentation::Publish::PublishManifestVerifiesLayoutHeadersAndHashes: PublishManifestVerifiesLayoutHeadersAndHashes

#[test]
fn PublishManifestVerifiesLayoutHeadersAndHashes() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-publish");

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

	let Manifest = Publish::Manifest::Fn(&At, &Target).expect("manifest");

	assert_eq!(Manifest.Schema, Publish::Manifest::Schema);

	assert_eq!(Manifest.Tree, "scratch");

	assert_eq!(Manifest.Base_URL, Publish::Host::Fn("scratch"));

	assert_eq!(Manifest.Directory, "Documentation/Rust/doc");

	let Wanted = Policy::Fn(&At).expect("policy text");

	assert_eq!(Manifest.Headers, Wanted);

	assert_eq!(
		Manifest.Headers_Digest,
		Hosted::Digest::Bytes::Fn(Wanted.as_bytes())
	);

	assert_eq!(
		Manifest.Cache_Policy,
		Publish::Cache_Policy::From_Headers(&Wanted).expect("cache policy")
	);

	assert_eq!(
		Manifest.Cache_Policy.HTML,
		Publish::Cache_Policy::HTML_Cache_Control
	);

	assert_eq!(
		Manifest.Cache_Policy.Immutable,
		Publish::Cache_Policy::Immutable_Cache_Control
	);

	assert!(Manifest.Files.iter().any(|Each| Each.Path == "index.html"));

	assert!(Manifest.Files.iter().any(|Each| Each.Path == "_headers"));

	let (Tree_Digest, _) =
		Hosted::Digest::Tree::Directory(&Doc).expect("tree digest");

	assert_eq!(Manifest.Files_Digest, Tree_Digest);

	assert_eq!(Manifest.Cache_Key, Publish::Manifest::Cache_Key(&Manifest));

	let mut Invalid_Tree = Manifest.clone();

	Invalid_Tree.Tree = String::new();

	assert!(!Publish::Cache::Record(&At, &Invalid_Tree));

	assert!(!Publish::Cache::Current(&At, &Invalid_Tree));

	let mut Invalid_Source = Manifest.clone();

	Invalid_Source.Cache_Key = String::new();

	assert!(!Publish::Cache::Record(&At, &Invalid_Source));

	assert!(Manifest.Links.is_empty());

	let Verified =
		Publish::Verify::Fn(&At, &Target, None).expect("verify publish");

	assert_eq!(Verified, Manifest);

	assert!(Publish::Cache::Record(&At, &Manifest));

	assert!(Publish::Cache::Current(&At, &Manifest));

	assert!(!Publish::Cache::Record(&At, &Invalid_Tree));

	assert!(!Publish::Cache::Record(&At, &Invalid_Source));

	assert!(Publish::Cache::Current(&At, &Manifest));

	assert!(Publish::Cache::Expected(&At, "scratch")
		.is_some_and(|Each| Each.Cache_Key == Manifest.Cache_Key));

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("verify current");

	let Expected =
		Publish::Cache::Expected(&At, "scratch").expect("expected manifest");

	assert_eq!(Expected.Cache_Key, Manifest.Cache_Key);

	fs::write(Doc.join("extra.html"), "<p>extra</p>").expect("extra file");

	let Changed = Publish::Manifest::Fn(&At, &Target).expect("changed manifest");

	assert_ne!(Changed.Cache_Key, Manifest.Cache_Key);

	assert!(!Publish::Cache::Current(&At, &Changed));

	assert!(Publish::Verify::Fn(&At, &Target, Some(&Expected)).is_err());

	assert!(Verify::Fn(&At, std::slice::from_ref(&Target)).is_err());

	fs::remove_file(Doc.join("extra.html")).expect("remove extra");

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("verify after remove");

	fs::write(Doc.join("_headers"), "/*\n  stale\n").expect("stale headers");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	assert!(Verify::Fn(&At, std::slice::from_ref(&Target)).is_err());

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
