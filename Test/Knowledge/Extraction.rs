//! # LibraryMaintain::Test::Knowledge::Extraction: one operation, read from the pinned source
//!
//! ## Contract
//!
//! - `Extract::Fn::Fn(<Request>)`: for `DiskFileSystemProviderClient::stat`
//!   returns identity `VSCode.localFilesystem.stat`, invocation
//!   `RequestResponse`, one `URI` parameter, an asynchronous `IStat` outcome,
//!   and no explicit cancellation token.
//! - `TypeScript::Fn::Fn(<Record>)`: renders a projection containing `export
//!   const FileStat`, `"localFilesystem"` and `"stat"`.
//!
//! ## Limits
//!
//! - Reads one pinned vendored client and one operation; asserts source
//!   annotation text, not lowered types.
//!
//! Because: a hand-written fixture proves only that the parser parses the
//! fixture; the pinned file is the source the construction consumes.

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

/// Read the pinned client and assert the operation it declares.
#[test]
fn Stat() {
	let Root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Path = Root.join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/\
		 common/diskFileSystemProviderClient.ts",
	);

	let Text =
		std::fs::read_to_string(&Path).expect("the pinned client is readable");

	let Record = Extract::Fn::Fn(&Extract::Request::ExtractRequestRow {
		Class: "DiskFileSystemProviderClient",

		Constant: "LOCAL_FILE_SYSTEM_CHANNEL_NAME",

		Method: "stat",

		Path: "src/vs/platform/files/common/diskFileSystemProviderClient.ts",

		Text: &Text,
	})
	.expect("the operation is extracted");

	assert_eq!(Record.Identity, "VSCode.localFilesystem.stat");

	assert_eq!(Record.Invocation, "RequestResponse");

	assert_eq!(Record.Parameter.len(), 1);

	assert!(Record.Parameter[0].Type.contains("URI"));

	assert!(Record.Outcome.Type.contains("IStat"));

	assert!(Record.Outcome.Asynchronous);

	assert!(!Record.Cancellation.ExplicitToken);

	let Projection =
		TypeScript::Fn::Fn(&Record).expect("the projection renders");

	assert!(Projection.contains("export const FileStat"));

	assert!(Projection.contains("\"localFilesystem\""));

	assert!(Projection.contains("\"stat\""));
}

use std::path::PathBuf;

use ::CodegenEngine::Engine::Contract::TypeScript;
use Derive::IPC::Extract;
