//! # Knowledge::Extraction: one operation, read from the pinned source
//!
//! ## What this is
//!
//! The extraction witness: the vendored VS Code client at the pinned revision
//! is parsed, `localFilesystem.stat` is selected, and the record's channel,
//! identity, parameter and result are asserted against the text that is
//! actually on disk.
//!
//! ## Why it exists
//!
//! A record built from a hand-written fixture proves the parser can parse the
//! fixture. Reading the pinned file proves the extraction works on the source
//! the construction will actually consume - and a revision drift fails here
//! rather than in a generated artifact.
//!
//! ## What it refuses
//!
//! - A copied fixture: the path is the vendored tree, not a test copy.
//! - An assertion on a lowered type: the record carries the annotation text,
//!   and the test asserts what the source writes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

use std::path::PathBuf;

use Maintain::{Codegen::Contract::TypeScript, Derive::IPC::Extract};

/// Read the pinned client and assert the operation it declares.
#[test]
fn Stat() {
	let Root:PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Path = Root.join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/\
		 common/diskFileSystemProviderClient.ts",
	);

	let Text =
		std::fs::read_to_string(&Path).expect("the pinned client is readable");

	let Record = Extract::Fn(&Extract::Request {
		Text:&Text,

		Path:"src/vs/platform/files/common/diskFileSystemProviderClient.ts",

		Constant:"LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Class:"DiskFileSystemProviderClient",

		Method:"stat",
	})
	.expect("the operation is extracted");

	assert_eq!(Record.Identity, "VSCode.localFilesystem.stat");

	assert_eq!(Record.Invocation, "RequestResponse");

	assert_eq!(Record.Parameter.len(), 1);

	assert!(Record.Parameter[0].Type.contains("URI"));

	assert!(Record.Outcome.Type.contains("IStat"));

	assert!(Record.Outcome.Asynchronous);

	assert!(!Record.Cancellation.ExplicitToken);

	let Projection = TypeScript::Fn(&Record).expect("the projection renders");

	assert!(Projection.contains("export const FileStat"));

	assert!(Projection.contains("\"localFilesystem\""));

	assert!(Projection.contains("\"stat\""));
}
