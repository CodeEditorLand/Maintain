//! # LibraryMaintain::Test::OxcFacade: the direct OXC/tsrs/lightningcss import ratchet
//!
//! Static tests for the Syntactic facade propagation slice: the scanner counts
//! direct upstream imports and inline upstream paths, ignores comments and
//! facade paths, and the live tree has no production file outside
//! `Substrate/Syntactic` that still imports the raw toolkits. Not executed
//! while builds are paused; run with `cargo test -p Maintain --test OxcFacade`
//! and `Maintain Validate --Only oxc-facade`.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use LibraryMaintain::Validate::Check::Oxc_Facade::{Counts, Scan, Scan_Text};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn scan_text_counts_direct_imports_ast_visit_and_qualified_paths() {
	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Rest/Source/Sample.rs",
		"use oxc_ast::ast::Program;\nuse oxc_ast_visit::Visit;\nlet X:oxc_span::Span;\n",
		&mut Counts,
	);

	assert_eq!(Counts.Direct_Import_Files, 1);

	assert_eq!(Counts.Direct_Import_Lines, 2);

	assert_eq!(Counts.Ast_Visit_Files, 1);

	assert_eq!(Counts.Qualified_Path_Lines, 1);

	assert_eq!(Counts.Scopes.get("Element/Rest").copied(), Some(1));
}

#[test]
fn scan_text_accepts_facade_paths_and_ignores_comments() {
	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Echo/Source/Sample.rs",
		"use Syntactic::TypeScript::Oxc::Ast::ast::Program;\nuse Syntactic::TypeScript::Traverse::{Visit, walk};\n// oxc_ast::ast::Program in a line comment\n/* oxc_span::Span in a block comment */\n",
		&mut Counts,
	);

	assert_eq!(Counts.Direct_Import_Files, 0);

	assert_eq!(Counts.Direct_Import_Lines, 0);

	assert_eq!(Counts.Ast_Visit_Files, 0);

	assert_eq!(Counts.Qualified_Path_Lines, 0);

	assert_eq!(Counts.Facade_Files, 1);
}

#[test]
fn live_tree_has_no_direct_upstream_imports_outside_syntactic() {
	let Counts = Scan(&root());

	assert_eq!(
		Counts.Direct_Import_Files, 0,
		"direct upstream import files: {:?}",
		Counts.Direct_Samples
	);

	assert_eq!(Counts.Direct_Import_Lines, 0);

	assert_eq!(
		Counts.Ast_Visit_Files, 0,
		"direct oxc_ast_visit files: {:?}",
		Counts.Ast_Visit_Samples
	);

	assert_eq!(
		Counts.Qualified_Path_Lines, 0,
		"inline upstream path lines: {:?}",
		Counts.Qualified_Samples
	);

	assert!(
		Counts.Facade_Files > 0,
		"production files must use the Syntactic facade"
	);

	assert!(Counts.Files_Scanned > 0);
}
