//! # Test::Documentation::Documentation::Header::HeaderRefusesAnEmptySource: HeaderRefusesAnEmptySource

#[test]
fn Fn() {
	let At = crate::Support::Scratch::Fn("documentation-empty");

	let Source = At.join("Element/Maintain/DocumentationCore/Source");

	fs::create_dir_all(&Source).expect("source");

	fs::write(Source.join("_headers"), "\n").expect("policy");

	assert!(Header::Fn(&At, &At).is_err());

	assert!(!At.join(Tree::Path).join("doc").join("_headers").exists());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Verify};
