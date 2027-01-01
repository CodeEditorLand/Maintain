//! # Test::Documentation::Documentation::Publish::PublishAggregateLinksMatchIndex: PublishAggregateLinksMatchIndex

#[test]
fn PublishAggregateLinksMatchIndex() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-aggregate");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n");

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Target = Scope::Struct {
		Name:Render::Aggregate::Const.to_string(),

		Directory:At.clone(),
	};

	let Outcome = Render::Aggregate::Build(&At, &Target, &Active)
		.expect("aggregate build");

	assert_eq!(Outcome.Code, 0);

	let Manifest = Publish::Manifest::Fn(&At, &Target).expect("aggregate manifest");

	assert_eq!(Manifest.Base_URL, "https://rust.documentation.editor.land/");

	assert_eq!(Manifest.Directory, "Documentation/Rust/doc");

	assert_eq!(Manifest.Links.len(), 2);

	assert!(Manifest
		.Links
		.iter()
		.any(|Each| Each.Name == "Alpha" && Each.URL == Publish::Host::Fn("Alpha")));

	assert!(Manifest
		.Links
		.iter()
		.any(|Each| Each.Name == "Beta" && Each.URL == Publish::Host::Fn("Beta")));

	Publish::Verify::Fn(&At, &Target, None).expect("aggregate publish verify");

	let Index = At.join(Tree::Path).join("doc").join("index.html");

	let Page = fs::read_to_string(&Index).expect("index");

	let Tampered = Page.replace(&Publish::Host::Fn("Beta"), "https://example.invalid/");

	assert_ne!(Tampered, Page);

	fs::write(&Index, Tampered).expect("tamper index");

	assert!(Publish::Verify::Fn(&At, &Target, None).is_err());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
};

use ::DocumentationCore::{
	Scope,
	Tree,
};

use LibraryMaintain::Documentation::{
	Publish,
	Render,
};
