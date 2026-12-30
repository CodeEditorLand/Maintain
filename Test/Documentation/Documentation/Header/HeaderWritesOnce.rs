//! # Test::Documentation::Documentation::Header::HeaderWritesOnce: HeaderWritesOnce

#[test]
fn Fn() {
	let At = crate::Support::Scratch::Fn("documentation-header");

	let File = At.join(Tree::Path).join("doc").join("_headers");

	Header::Fn(&At, &At).expect("first write");

	let First = fs::read_to_string(&File).expect("policy");

	assert!(First.contains("frame-ancestors https://editor.land"));

	assert!(First.contains("Cache-Control: public, max-age=0, must-revalidate"));

	assert!(First.contains("! Cache-Control"));

	assert!(First.contains("Cache-Control: public, max-age=31536000, immutable"));

	crate::Support::Mode::Fn(&File, 0o444);

	Header::Fn(&At, &At).expect("a second run writes nothing");

	assert_eq!(First, fs::read_to_string(&File).expect("policy"));

	crate::Support::Mode::Fn(&File, 0o644);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Verify};
