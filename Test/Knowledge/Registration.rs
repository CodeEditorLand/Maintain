//! # LibraryMaintain::Test::Knowledge::Registration: the container's seams, read from source
//!
//! ## Contract
//!
//! - `Extract::Fn::Fn(<Text>, "extHost.common.services.ts")`: yields at least 30
//!   `Singleton` records, including
//!   `IExtHostCommands`/`ExtHostCommands`/`Eager` and
//!   `ILoggerService`/`Delayed`.
//! - `Extract::Receipt::Fn(<Text>, "extHost.common.services.ts")`: reports
//!   `Recognized >= 30`, `Candidate == Recognized`, and `Unsupported == 0`.
//! - `Extract::Fn::Fn(<Text>, "serverServices.ts")`: yields
//!   `IFileService`/`fileService`/`Collection` and only `Collection` bindings.
//!
//! ## Limits
//!
//! - Reads two pinned upstream modules only; it does not test other
//!   registration shapes.
//!
//! Because: a fixture written against a remembered shape would pass while the
//! real file produced nothing.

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

use LibraryMaintain::Derive::Registration::Extract;

/// One exact registration is read, and the module yields many.
#[test]
fn ReadsUpstreamRegistrations() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/\
		 common/extHost.common.services.ts",
	);

	let Text = std::fs::read_to_string(&Path).expect("the module is readable");

	let Records = Extract::Fn::Fn(&Text, "extHost.common.services.ts")
		.expect("the registrations are extracted");

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "IExtHostCommands"
				&& Each.Implementation == "ExtHostCommands"
				&& Each.Lifecycle == "Eager"
		}),
		"an eager registration is read with its contract and implementation"
	);

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "ILoggerService" && Each.Lifecycle == "Delayed"
		}),
		"a delayed registration keeps its lifecycle"
	);

	assert!(Records.len() >= 30, "the module registers many services, not one");

	let Receipt = Extract::Receipt::Fn(&Text, "extHost.common.services.ts")
		.expect("the pass is counted");

	assert!(
		Receipt.Recognized >= 30,
		"the receipt counts the records the pass produced"
	);

	assert_eq!(
		Receipt.Candidate, Receipt.Recognized,
		"every candidate in this module is a simple registration"
	);

	assert_eq!(
		Receipt.Unsupported, 0,
		"nothing here is named a registration and then left unread"
	);

	assert!(
		Records.iter().all(|Each| Each.Kind == "Singleton"),
		"this module registers singletons, so every record is one"
	);

	let Server = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/server/node/\
		 serverServices.ts",
	);

	let Text = std::fs::read_to_string(&Server)
		.expect("the server module is readable");

	let Bindings = Extract::Fn::Fn(&Text, "serverServices.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Implementation == "fileService"
				&& Each.Kind == "Collection"
		}),
		"a services.set binding is a collection edge, not a singleton \
		 registration"
	);

	assert!(
		Bindings.iter().all(|Each| Each.Kind == "Collection"),
		"serverServices.ts binds instances; it does not call registerSingleton"
	);
}
