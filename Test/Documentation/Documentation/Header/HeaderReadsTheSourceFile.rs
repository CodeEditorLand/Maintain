//! # Test::Documentation::Documentation::Header::HeaderReadsTheSourceFile: HeaderReadsTheSourceFile

#[test]
fn Fn() {
	let At = crate::Support::Scratch::Fn("documentation-source");

	let Source = At.join("Element/Maintain/DocumentationCore/Source");

	fs::create_dir_all(&Source).expect("source");

	fs::write(Source.join("_headers"), "/*\n  X-Test: one\n").expect("policy");

	Header::Fn(&At, &At).expect("write");

	let Written =
		fs::read_to_string(At.join(Tree::Path).join("doc").join("_headers"))
			.expect("policy");

	assert_eq!(Written, "/*\n  X-Test: one\n");

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Verify};
