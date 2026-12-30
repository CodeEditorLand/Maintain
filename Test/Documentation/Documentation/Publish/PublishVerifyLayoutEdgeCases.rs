//! # Test::Documentation::Documentation::Publish::PublishVerifyLayoutEdgeCases: PublishVerifyLayoutEdgeCases

#[test]
fn Fn() {
	let _Serial = crate::Support::Land::Serial();

	let At = crate::Support::Land::Fn("documentation-publish-layout-edges");

	let _Environment = crate::Support::Land::Isolate(&At);

	Hosted::Stage::Reset();

	let Alpha = crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	Header::Fn(&At, &Alpha.Directory).expect("policy");

	let Doc = Alpha.Directory.join(Tree::Path).join("doc");

	fs::write(Doc.join("index.html"), "<p>alpha</p>").expect("index");

	let Manifest = Publish::Manifest::Fn(&At, &Alpha).expect("manifest");

	assert_eq!(Manifest.Tree, "Alpha");

	Publish::Verify::Fn(&At, &Alpha, None).expect("verify alpha");

	let Wrong_Name = Scope::Struct {
		Name:"Beta".to_string(),

		Directory:Alpha.Directory.clone(),
	};

	let Layout =
		Publish::Verify::Fn(&At, &Wrong_Name, None).expect_err("layout mismatch");

	assert!(Layout.contains("element tree layout mismatch"), "{Layout}");

	let Wrong_Aggregate = Scope::Struct {
		Name:Render::Aggregate::Const.to_string(),

		Directory:Alpha.Directory.clone(),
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

	let _ = fs::remove_dir_all(&At);
}

use std::fs;

use LibraryMaintain::Documentation::{Header, Publish, Render, Scope, Tree};
