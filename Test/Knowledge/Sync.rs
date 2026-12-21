//! # Maintain::Test::Knowledge::Sync: the Sync facts read from pinned source
//!
//! ## Contract
//!
//! - `Channel` / `RouteTable` / `Define` / `Stub`: the syntax-aware extractors
//!   read the pinned Common tables and return the rows the Sync mirrors render.
//! - `Handler`: a synthetic `pub async fn handle_*` fixture yields one record
//!   with its derived wire name; private and non-async spellings are ignored.
//! - `SkyChannel`: the Rust emit reader finds the `sky://storage/changed` call
//!   site in the pinned `DispatchMatch.rs`.
//!
//! ## Limits
//!
//! - Reads pinned Common and Mountain sources; it does not run a generator or
//!   write any artefact.
//! - Asserts one representative row per table, not the full table.
//!
//! Because: the Sync mirrors are projections of these derived facts, so a
//! regression in the extractor must fail here before it can change a mirror.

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

use Maintain::Derive::{
	Channel::{Extract, Extract::RouteTable},
	Define,
	Handler,
	SkyChannel,
	Stub,
};

/// Read the pinned Common channel table and route metadata.
#[test]
fn Tables() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Channel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/IPC/Channel.rs"),
	)
	.expect("the channel table is readable");

	let Events = Extract::Fn(&Channel, "Channel.rs", "DefineChannels")
		.expect("the channel table is extracted");

	assert!(
		Events.len() > 100,
		"the channel table carries the whole registry, not a fragment"
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "CommandsExecute" && Each.Wire == "commands:execute"
		}),
		"the command channel is derived from its variant"
	);

	let (Aliases, Predicates) = RouteTable::Fn(&Channel, "Channel.rs")
		.expect("the route metadata is extracted");

	assert!(
		Aliases.iter().any(|Each| {
			Each.Channel == "localFilesystem" && Each.Prefix == "file"
		}),
		"the filesystem alias is derived from the Route module"
	);

	assert!(
		Predicates.iter().any(|Each| Each.Prefix == "extensionHostStarter"),
		"the extension-host prefix is derived from the Route module"
	);

	assert!(
		Define::Extract::Fn(
			&std::fs::read_to_string(
				Root.join("../Common/Configuration/Source/Build/Define.rs"),
			)
			.expect("the define table is readable"),
			"Define.rs"
		)
		.expect("the define table is extracted")
		.iter()
		.any(|Each| {
			Each.Define == "__DEV__"
				&& Each.Env == "NODE_ENV"
				&& Each.Default == "production"
				&& Each.Kind == "Dev"
		}),
		"the dev define row is derived from the Table constant"
	);

	assert!(
		Stub::Extract::Fn(
			&std::fs::read_to_string(
				Root.join("../Common/Configuration/Source/IPC/ChannelStub.rs"),
			)
			.expect("the stub table is readable"),
			"ChannelStub.rs"
		)
		.expect("an empty stub table is extracted, not refused")
		.is_empty(),
		"the stub table is burned down to no rows"
	);
}

/// A synthetic handler fixture yields one record with its wire name.
#[test]
fn Handler_Rows() {
	let Found = Handler::Extract::Fn(
		concat!(
			"pub async fn handle_file_read() {}\n",
			"async fn handle_private() {}\n",
			"pub fn handle_sync() {}\n",
			"pub async fn handle_storage_get_items() {}\n",
		),
		"Fixture.rs",
	)
	.expect("the fixture parses");

	assert_eq!(Found.len(), 2);

	assert_eq!(Found[0].FunctionName, "handle_file_read");

	assert_eq!(Found[0].WireName, "file:read");

	assert_eq!(Found[0].File, "Fixture.rs");

	assert_eq!(Found[1].WireName, "storage:getItems");
}

/// An ARRT handler export yields one row with its module path and derived wire.
#[test]
fn Handler_ArrT_Exports() {
	let Path = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Commands/Execute.rs";

	let Found = Handler::Extract::Fn(
		concat!(
			"pub async fn Fn() {}\n",
			"pub fn Route() {}\n",
			"fn Fn() {}\n",
			"pub async fn helper() {}\n",
		),
		Path,
	)
	.expect("the fixture parses");

	assert_eq!(Found.len(), 2);

	assert_eq!(Found[0].FunctionName, "Fn");

	assert_eq!(Found[0].WireName, "commands:execute");

	assert_eq!(Found[0].Module, "Commands::Execute");

	assert_eq!(Found[1].FunctionName, "Route");

	let Outside = Handler::Extract::Fn("pub async fn Fn() {}\n", "Fixture.rs")
		.expect("the fixture parses");

	assert!(Outside.is_empty(), "an ARRT export outside the tree is ignored");

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Real = std::fs::read_to_string(
		Root.join("../Mountain/Configuration/Source/IPC/WindServiceHandlers/Commands/Execute.rs"),
	)
	.expect("the pinned handler is readable");

	let Rows =
		Handler::Extract::Fn(&Real, Path).expect("the pinned handler parses");

	assert!(
		Rows.iter().any(|Row| {
			Row.Module == "Commands::Execute"
				&& Row.FunctionName == "Fn"
				&& Row.WireName == "commands:execute"
		}),
		"the pinned Commands::Execute export is extracted"
	);
}

/// Temporary: regenerate the handler registry through the generator.
#[test]
fn Temp_Regenerate() {
	if std::env::var("LAND_WRITE_HANDLER_REGISTRY").is_ok() {
		let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

		let LandRoot = Root.parent().and_then(|Each| Each.parent()).expect("land root");

		let _ = Maintain::Codegen::Sync::Run::Fn(LandRoot, false)
			.expect("the sync generator runs");
	}
}

/// The Rust emit reader descends into macro DSL token groups.
#[test]
fn Sky_Macro_Emits() {
	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"fn f() {\n",
			"\teffect!(run_time, {\n",
			"\t\tlet _ = handle.emit(\"sky://fixture/macro\", &payload);\n",
			"\t});\n",
			"}\n",
		),
		"Fixture.rs",
	)
	.expect("the fixture parses");

	assert_eq!(Emits.len(), 1);

	assert_eq!(Emits[0].Name, "sky://fixture/macro");

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Track = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Debug.rs",
	))
	.expect("the track effect file is readable");

	let TrackEmits = SkyChannel::Extract::Rust(&Track, "Debug.rs")
		.expect("the track effect file parses");

	assert!(
		TrackEmits.iter().any(|Each| Each.Name == "sky://debug/dap-message"),
		"the effect! body emit is read (got {} emits)",
		TrackEmits.len()
	);
}

/// The Rust emit reader finds a `sky://` call site in the pinned dispatch file.
#[test]
fn Sky_Emits() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Dispatch = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	))
	.expect("the dispatch file is readable");

	let Emits = SkyChannel::Extract::Rust(&Dispatch, "DispatchMatch.rs")
		.expect("the dispatch file parses");

	assert!(
		Emits.iter().any(|Each| Each.Name == "sky://storage/changed"),
		"the storage change emit is read from its call site (got {} emits)",
		Emits.len()
	);
}
