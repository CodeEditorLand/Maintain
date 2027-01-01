//! # Test::Documentation::Documentation::Publish::PublishVerifyLayoutEdgeCases: PublishVerifyLayoutEdgeCases

#[test]
fn PublishVerifyLayoutEdgeCases() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-layout-edges");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Alpha =
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	Header::Fn(&At, &Alpha.Directory).expect("policy");

	let Doc = Alpha.Directory.join(Tree::Path).join("doc");

	fs::write(Doc.join("index.html"), "<p>alpha</p>").expect("index");

	let Manifest = Publish::Manifest::Fn(&At, &Alpha).expect("manifest");

	assert_eq!(Manifest.Tree, "Alpha");

	Publish::Verify::Fn(&At, &Alpha, None).expect("verify alpha");

	let Wrong_Name = Scope::Struct {
		Name: "Beta".to_string(),

		Directory: Alpha.Directory.clone(),
	};

	let Layout = Publish::Verify::Fn(&At, &Wrong_Name, None)
		.expect_err("layout mismatch");

	assert!(Layout.contains("element tree layout mismatch"), "{Layout}");

	let Wrong_Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: Alpha.Directory.clone(),
	};

	let Aggregate = Publish::Verify::Fn(&At, &Wrong_Aggregate, None)
		.expect_err("aggregate directory");

	assert!(
		Aggregate.contains("aggregate tree directory is not the Land root"),
		"{Aggregate}"
	);

	fs::remove_file(Doc.join("index.html")).expect("remove index");

	let Missing_Index =
		Publish::Verify::Fn(&At, &Alpha, None).expect_err("missing index");

	assert_eq!(Missing_Index, "index.html missing from publish manifest");

	fs::remove_file(Doc.join("_headers")).expect("remove headers");

	let Missing_Headers =
		Publish::Verify::Fn(&At, &Alpha, None).expect_err("missing headers");

	assert!(Missing_Headers.starts_with("_headers:"), "{Missing_Headers}");

	let Bad_Dir = At.join("Element/Bad");

	fs::create_dir_all(Bad_Dir.join(Tree::Path).join("doc")).expect("bad doc");

	fs::write(Bad_Dir.join("Cargo.toml"), "not = [valid")
		.expect("bad manifest");

	Header::Fn(&At, &Bad_Dir).expect("bad policy");

	fs::write(
		Bad_Dir.join(Tree::Path).join("doc").join("index.html"),
		"<p>bad</p>",
	)
	.expect("bad index");

	let Bad = Scope::Struct { Name: "Bad".to_string(), Directory: Bad_Dir };

	Publish::Manifest::Fn(&At, &Bad).expect("bad manifest inventory");

	let Targets_Error =
		Publish::Verify::Fn(&At, &Bad, None).expect_err("bad targets");

	assert!(Targets_Error.contains("Cargo.toml"), "{Targets_Error}");

	let Missing_Manifest_Dir = At.join("Element/NoManifest");

	fs::create_dir_all(Missing_Manifest_Dir.join(Tree::Path).join("doc"))
		.expect("no manifest doc");

	Header::Fn(&At, &Missing_Manifest_Dir).expect("no manifest policy");

	fs::write(
		Missing_Manifest_Dir.join(Tree::Path).join("doc").join("index.html"),
		"<p>no manifest</p>",
	)
	.expect("no manifest index");

	let No_Manifest = Scope::Struct {
		Name: "NoManifest".to_string(),

		Directory: Missing_Manifest_Dir,
	};

	Publish::Manifest::Fn(&At, &No_Manifest).expect("no manifest inventory");

	let Missing_Manifest = Publish::Verify::Fn(&At, &No_Manifest, None)
		.expect_err("missing Cargo.toml");

	assert!(Missing_Manifest.contains("Cargo.toml"), "{Missing_Manifest}");

	let _ = fs::remove_dir_all(&At);
}

use std::fs;

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
