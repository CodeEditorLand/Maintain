//! # Documentation: the policy is written once and a stale tree is refused
//!
//! ## What this is
//!
//! A scratch rustdoc tree, the `_headers` writer run twice, the policy read
//! from the source file and from the copy compiled in, and the verify pass run
//! against a tree stamped with the active renderer, against one stamped with a
//! different renderer, and against one carrying an older policy.
//!
//! ## Why it exists
//!
//! The policy is the only hand-maintained file in a tree, and a render deletes
//! the tree it replaces, so restoring it has to be idempotent: a second render
//! that rewrote the file would put a diff in every commit for a file nobody
//! changed. The proof here is a read-only file - a second write would fail, so
//! a second run that succeeds did not write. The other half is the gate: a set
//! of trees built by different renderers cannot be published together, and the
//! verb has to say so with a refusal rather than a line nobody reads.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::{
	fs,
	os::unix::fs::PermissionsExt,
	path::{Path, PathBuf},
};

use Maintain::Documentation::{Header, Scope, Tree, Verify};

/// A fresh scratch directory with a tree's `doc/` in place.
fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"maintain-{}-{}",
		Name,
		std::process::id()
	));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(At.join(Tree::Path).join("doc")).expect("scratch");

	At
}

/// Set one file's mode, so a write that should not happen would fail.
fn Mode(File:&Path, Bits:u32) {
	let mut Permissions = fs::metadata(File).expect("metadata").permissions();

	Permissions.set_mode(Bits);

	fs::set_permissions(File, Permissions).expect("permissions");
}

#[test]
fn HeaderWritesOnce() {
	let At = Scratch("documentation-header");

	let File = At.join(Tree::Path).join("doc").join("_headers");

	Header::Fn(&At, &At).expect("first write");

	let First = fs::read_to_string(&File).expect("policy");

	assert!(First.contains("frame-ancestors https://editor.land"));

	Mode(&File, 0o444);

	Header::Fn(&At, &At).expect("a second run writes nothing");

	assert_eq!(First, fs::read_to_string(&File).expect("policy"));

	Mode(&File, 0o644);

	let _ = fs::remove_dir_all(&At);
}

#[test]
fn VerifyRefusesAStaleTree() {
	let At = Scratch("documentation-verify");

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name:"scratch".to_string(), Directory:At.clone() };

	let Active =
		Maintain::Runtime::Command::Version::Fn("rustdoc", &["--version"]);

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

#[test]
fn HeaderReadsTheSourceFile() {
	let At = Scratch("documentation-source");

	let Source = At.join("Element/Maintain/Configuration/Source/Documentation");

	fs::create_dir_all(&Source).expect("source");

	fs::write(Source.join("_headers"), "/*\n  X-Test: one\n").expect("policy");

	Header::Fn(&At, &At).expect("write");

	let Written =
		fs::read_to_string(At.join(Tree::Path).join("doc").join("_headers"))
			.expect("policy");

	assert_eq!(Written, "/*\n  X-Test: one\n");

	let _ = fs::remove_dir_all(&At);
}

#[test]
fn HeaderRefusesAnEmptySource() {
	let At = Scratch("documentation-empty");

	let Source = At.join("Element/Maintain/Configuration/Source/Documentation");

	fs::create_dir_all(&Source).expect("source");

	fs::write(Source.join("_headers"), "\n").expect("policy");

	assert!(Header::Fn(&At, &At).is_err());

	let _ = fs::remove_dir_all(&At);
}

#[test]
fn VerifyRefusesAStalePolicy() {
	let At = Scratch("documentation-policy");

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name:"scratch".to_string(), Directory:At.clone() };

	let Active =
		Maintain::Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("index");

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("a current tree");

	fs::write(Doc.join("_headers"), "/*\n  stale\n").expect("policy");

	assert!(Verify::Fn(&At, std::slice::from_ref(&Target)).is_err());

	let _ = fs::remove_dir_all(&At);
}
