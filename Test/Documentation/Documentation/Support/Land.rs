//! # Test::Documentation::Documentation::Support::Land: Scratch Land roots and fake tree builders for render cases.

/// A fresh scratch Land root with no Elements yet.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("maintain-documentation-render", Name)
}

/// Add one Element tree with a manifest, one Rust source file and a doc
/// directory.
pub(crate) fn Element(Root: &Path, Name: &str, Source: &str) -> Scope::Struct {
	let Directory = Root.join("Element").join(Name);

	fs::create_dir_all(Directory.join("Configuration/Source"))
		.expect("element source directory");

	fs::write(
		Directory.join("Cargo.toml"),
		format!("[package]\nname = \"{Name}\"\nversion = \"0.1.0\"\n"),
	)
	.expect("element manifest");

	fs::write(Directory.join("Configuration/Source/Library.rs"), Source)
		.expect("element source");

	fs::create_dir_all(Directory.join(Tree::Path).join("doc"))
		.expect("element doc directory");

	Scope::Struct { Name: Name.to_string(), Directory }
}

/// Fake tree builder: writes a current index page and counts invocations.
pub(crate) fn Fake(
	_Root: &Path,
	Target: &Scope::Struct,
	Active: &str,
	Calls: &AtomicUsize,
) -> Type<Outcome::Struct> {
	let Doc = Target.Directory.join(Tree::Path).join("doc");

	fs::create_dir_all(&Doc).expect("fake doc directory");

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("fake index");

	Calls.fetch_add(1, Ordering::SeqCst);

	Ok(Outcome::Struct {
		Name: Target.Name.clone(),

		Code: 0,

		Stdout: String::new(),

		Stderr: String::new(),

		Cache: Cache_Status::Uncached,

		Why: Why_Rebuilt::Always_Run,

		Input_Digest: String::new(),

		Output_Digest: None,

		Changed: false,
	})
}

use std::{
	fs,
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use ::Generator::Runtime::Error::Result::Type;
use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use ::DocumentationCore::{Scope, Tree};
use LibraryMaintain::Documentation::Render::Outcome;
