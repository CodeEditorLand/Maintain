//! # Test::Documentation::Documentation::Verify::VerifyRefusesAStaleTree: VerifyRefusesAStaleTree

#[test]
fn VerifyRefusesAStaleTree() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-verify");

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name:"scratch".to_string(), Directory:At.clone() };

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("index");

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("a current tree");

	fs::write(
		Doc.join("index.html"),
		"<p>1.0.0-nightly (000000000 2000-01-01)</p>",
	)
	.expect("index");

	assert!(Verify::Fn(&At, std::slice::from_ref(&Target)).is_err());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
};

use ::DocumentationCore::{
	Header,
	Scope,
	Tree,
};

use LibraryMaintain::Documentation::Verify;
