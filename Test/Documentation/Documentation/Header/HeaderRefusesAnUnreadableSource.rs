//! # Test::Documentation::Documentation::Header::HeaderRefusesAnUnreadableSource: HeaderRefusesAnUnreadableSource

#[test]
fn HeaderRefusesAnUnreadableSource() {
	let At = crate::Support::Scratch::Fn("documentation-unreadable");

	let Source = At.join("Element/Maintain/DocumentationCore/Source");

	fs::create_dir_all(Source.join("_headers"))
		.expect("unreadable policy directory");

	assert!(Header::Fn(&At, &At).is_err());

	assert!(!At.join(Tree::Path).join("doc").join("_headers").exists());

	let _ = fs::remove_dir_all(&At);
}

use std::fs;

use ::DocumentationCore::{Header, Tree};
