//! # LibraryMaintain::Test::Knowledge::Sync: the Sync facts read from pinned source
//!
//! ## Contract
//!
//! - `Channel` / `RouteTable` / `Define` / `Stub`: the syntax-aware extractors
//!   read the pinned Common tables and return the rows the Sync mirrors render
//!   (`RouteTable` returns the `Alias`, `Predicate`, `Tier` and `Swallow`
//!   rows).
//! - `Handler`: a synthetic `pub async fn handle_*` fixture yields one record
//!   with its derived wire name; private and non-async spellings are ignored.
//! - `SkyChannel`: the Rust emit reader resolves string literals,
//!   `SkyEvent::Enum::<Variant>.AsStr()` through the event table, `emit_to`
//!   channel arguments (the second argument after the target), `LogSkyEmit`
//!   channel arguments, local `let` bindings, module `const` bindings and
//!   `match` expressions (one row per arm); `Join` folds both sides into one
//!   row per channel with each emitting file listed once; it finds the
//!   `sky://storage/changed` call site in the pinned `DispatchMatch.rs` and
//!   `sky://documents/open` in `OpenDocument.rs`; a `//! ## Legacy` module
//!   contributes no rows, a module-level `EVENT` wire contributes one row, and
//!   a `...::<Module>::Fn` helper reference attributes the helper's wire to
//!   the caller file through `Helpers`/`Resolve`.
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

use LibraryMaintain::Derive::{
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

	let (Aliases, Predicates, Tiers, Swallows) =
		RouteTable::Fn(&Channel, "Channel.rs")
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
		Tiers.iter().any(|Each| {
			Each.Prefix == "file" && Each.Capability == "FileSystem"
		}),
		"the file tier capability is derived from the Route module"
	);

	assert!(
		Swallows.iter().any(|Each| {
			Each.Channel == "statusbar:set"
				&& Each.Kind == "Native"
				&& Each.Owner == "Wind"
		}),
		"the status bar swallow row is derived from the Route module"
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

	assert!(
		Handler::Extract::Fn("pub async fn Fn() {}\n", "Fixture.rs")
			.expect("the fixture parses")
			.is_empty(),
		"an ARRT export outside the tree is ignored"
	);

	assert!(
		Handler::Extract::Fn(&std::fs::read_to_string(
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Mountain/Configuration/Source/IPC/WindServiceHandlers/Commands/Execute.rs"),
	)
	.expect("the pinned handler is readable"), Path).expect("the pinned handler parses").iter().any(|Row| {
			Row.Module == "Commands::Execute"
				&& Row.FunctionName == "Fn"
				&& Row.WireName == "commands:execute"
		}),
		"the pinned Commands::Execute export is extracted"
	);
}

/// An ARRT handler row resolves to the real IPC vocabulary wire when its
/// normalised module name matches, including acronym spellings, and falls
/// back to the path-derived wire when no vocabulary wire matches.
#[test]
fn Handler_Vocabulary_Wires() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Vocabulary = std::fs::read_to_string(
		Root.join("../../Substrate/Store/Source/Vocabulary.rs"),
	)
	.expect("the IPC vocabulary is readable");

	let Channel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/IPC/Channel.rs"),
	)
	.expect("the channel table is readable");

	let Wires = Handler::Extract::Wires(&Vocabulary, &Channel);

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Wire = |Path:&str| -> String {
		Handler::Extract::Join(
			"pub async fn Fn() {}\n",
			&format!("{Base}/{Path}"),
			&Wires,
		)
		.expect("the fixture parses")
		.first()
		.expect("one row")
		.WireName
		.clone()
	};

	assert_eq!(Wire("Terminal/TerminalCreate.rs"), "terminal:create");

	assert_eq!(
		Wire("Terminal/LocalPTYCreateProcess.rs"),
		"localPty:createProcess"
	);

	assert_eq!(Wire("Model/TextfileRead.rs"), "textFile:read");

	assert_eq!(Wire("UI/WorkSpacesGetFolders.rs"), "workspaces:getFolders");

	assert_eq!(
		Wire("Workspaces/EnterWorkSpace.rs"),
		"workspaces:enterWorkspace"
	);

	assert_eq!(Wire("Commands/Execute.rs"), "commands:execute");

	assert_eq!(
		Wire("Utilities/LocalhostURL/Get.rs"),
		"utilities:localhostURL:get",
		"an unmatched module keeps its path-derived wire"
	);
}

/// The Rust emit reader descends into macro DSL token groups.
#[test]
fn Sky_Macro_Emits() {
	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"fn f() {\n",
			"	effect!(run_time, {\n",
			"		let _ = handle.emit(\"sky://fixture/macro\", &payload);\n",
			"	});\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	assert_eq!(Emits.len(), 1);

	assert_eq!(Emits[0].Name, "sky://fixture/macro");

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Track = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Debug.rs",
	))
	.expect("the track effect file is readable");

	let TrackEmits = SkyChannel::Extract::Rust(&Track, "Debug.rs", &[])
		.expect("the track effect file parses");

	assert!(
		TrackEmits.iter().any(|Each| Each.Name == "sky://debug/dap-message"),
		"the effect! body emit is read (got {} emits)",
		TrackEmits.len()
	);
}

/// The Rust emit reader resolves module `const` chains and `match` arms.
#[test]
fn Sky_Const_And_Match_Emits() {
	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"const WIRE: &str = \"sky://fixture/const\";\n",
			"const ALIAS: &str = WIRE;\n",
			"fn f(Kind: u8) {\n",
			"	let _ = handle.emit(ALIAS, payload);\n",
			"	let Name = match Kind {\n",
			"		0 => \"sky://fixture/a\",\n",
			"		_ => \"sky://fixture/b\",\n",
			"	};\n",
			"	let _ = handle.emit(Name, payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec!["sky://fixture/const", "sky://fixture/a", "sky://fixture/b"]
	);
}

/// `Join` folds duplicate call sites from one file into a single emitter entry.
#[test]
fn Sky_Join_Dedupes_Emitter_Files() {
	let Emits = vec![
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"A.rs".to_string(),
		},
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"A.rs".to_string(),
		},
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"B.rs".to_string(),
		},
	];

	let Rows = SkyChannel::Extract::Join(&Emits, &[]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].Name, "sky://fixture/dedupe");

	assert_eq!(
		Rows[0].EmittedFrom,
		vec!["A.rs".to_string(), "B.rs".to_string()]
	);

	assert!(!Rows[0].ListenedFromSky);
}

/// The Rust emit reader resolves `emit_to`'s channel, not its target.
#[test]
fn Sky_Emit_To() {
	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"fn f() {\n",

			"	let _ = handle.emit_to(\"main\", \"sky://fixture/emit-to\", payload);\n",

			"	let _ = Emitter::emit_to(&handle, \"main\", \"sky://fixture/ufcs\", payload);\n",

			"}\n",
		),

		"Fixture.rs",

		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://fixture/emit-to", "sky://fixture/ufcs"]);
}

/// The Rust emit reader resolves `SkyEvent::Enum::<Variant>.AsStr()` through
/// the event table, the `LogSkyEmit` channel argument and a local `let`.
#[test]
fn Sky_Enum_Emits() {
	let Events = vec![
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"DocumentsOpen".to_string(),

			Wire:"sky://documents/open".to_string(),
		},
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"TreeViewCreate".to_string(),

			Wire:"sky://treeview/create".to_string(),
		},
	];

	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"fn f() {\n",
			"	handle.emit(SkyEvent::Enum::DocumentsOpen.AsStr(), payload);\n",
			"	LogSkyEmit(&handle, SkyEvent::Enum::DocumentsOpen.AsStr(), payload);\n",
			"	let Event_Name = SkyEvent::Enum::TreeViewCreate.AsStr().to_string();\n",
			"	handle.emit(Event_Name, payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&Events,
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"sky://documents/open",
			"sky://documents/open",
			"sky://treeview/create"
		]
	);

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Raw = LibraryMaintain::Codegen::Sync::SkyEvent::Raw(
		Root.parent().and_then(|Each| Each.parent()).expect("land root"),
	)
	.expect("the event table reads");

	let Open = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/Environment/DocumentProvider/OpenDocument.rs",
	))
	.expect("OpenDocument.rs is readable");

	let Found = SkyChannel::Extract::Rust(&Open, "OpenDocument.rs", &Raw)
		.expect("OpenDocument.rs parses");

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://documents/open"),
		"the document open emit is read through the event table (got {} emits)",
		Found.len()
	);

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://window/showTextDocument"),
		"the tuple-destructured LogSkyEmit channel is read through the helper's returned tuple (got {} emits)",
		Found.len()
	);
}

/// The Rust emit reader resolves an `Emit*` helper whose channel is argument 1
/// and a `LogSkyEmit` channel bound by destructuring a tuple-returning helper.
#[test]
fn Sky_Helper_And_Tuple_Emits() {
	let Emits = SkyChannel::Extract::Rust(
		concat!(
			"fn EmitSky(handle:&Handle, Channel:&str, Payload:Value) {\n",
			"	let _ = handle.emit(Channel, Payload);\n",
			"}\n",
			"fn AlreadyOpenEvent(uri:&str) -> (&'static str, Value) {\n",
			"	(\"sky://fixture/focus\", payload(uri))\n",
			"}\n",
			"fn f() {\n",
			"	EmitSky(handle, \"sky://fixture/helper\", payload);\n",
			"	let (Channel, Payload) = AlreadyOpenEvent(\"x\");\n",
			"	LogSkyEmit(handle, Channel, Payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://fixture/helper", "sky://fixture/focus"]);
}

/// Legacy modules and helper callers: a `//! ## Legacy` module contributes no
/// rows, a module-level `EVENT` wire contributes one, and a
/// `...::<Module>::Fn` reference attributes the helper's wire to the caller.
#[test]
fn Sky_Legacy_Event_And_Helper_Provenance() {
	let Legacy = SkyChannel::Extract::Rust(
		concat!(
			"//! ## Legacy\n",
			"//! unreachable\n",
			"fn f() { handle.emit(\"sky://fixture/legacy\", payload); }\n",
		),
		"Legacy.rs",
		&[],
	)
	.expect("the legacy fixture parses");

	assert!(
		Legacy.is_empty(),
		"a legacy module contributes no emits"
	);

	let Event = SkyChannel::Extract::Rust(
		"pub const EVENT:&str = \"sky://fixture/event\";\n",
		"VSCodeAPI/tile.rs",
		&[],
	)
	.expect("the event fixture parses");

	assert_eq!(Event.len(), 1);

	assert_eq!(Event[0].Name, "sky://fixture/event");

	let Emitter = SkyChannel::Extract::Rust(
		"pub fn Fn() { handle.emit(\"sky://fixture/helper\", payload); }\n",
		"Element/Mountain/Configuration/Source/RPC/Providers/DecorationsChanged.rs",
		&[],
	)
	.expect("the emitter fixture parses");

	let Helpers = SkyChannel::Extract::Helpers(
		concat!(
			"fn f() {\n",
			"	effect!(run_time, { Providers::DecorationsChanged::Fn(); });\n",
			"}\n",
		),
		"Element/Mountain/Configuration/Source/RPC/Dispatcher.rs",
	)
	.expect("the helper fixture parses");

	let Resolved = SkyChannel::Extract::Resolve(&Emitter, &Helpers);

	assert!(
		Resolved.iter().any(|Each| {
			Each.Name == "sky://fixture/helper"
				&& Each.File.ends_with("Dispatcher.rs")
		}),
		"the helper caller is attributed the helper's wire"
	);
}

/// A helper returning `Option<(&str, Value)>` with `Some((Const, ...))` match
/// arms resolves through `?`, and a dynamic `format!` prefix narrows to the
/// suffix literals named in the module instead of every wire sharing it.
#[test]
fn Sky_Option_Helper_And_Suffix_Narrowing() {
	let Events = vec![
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewSetTitle".to_string(),

			Wire:"sky://webview/setTitle".to_string(),
		},
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewSetHTML".to_string(),

			Wire:"sky://webview/set-html".to_string(),
		},
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewFindInFrame".to_string(),

			Wire:"sky://webview/findInFrame".to_string(),
		},
	];

	let Option_Helper = SkyChannel::Extract::Rust(
		concat!(
			"const FindInFrame_Event:&str = \"sky://webview/findInFrame\";\n",
			"fn Event_Of(Command:&str) -> Option<(&'static str, Value)> {\n",
			"	match Command {\n",
			"		\"webview:findInFrame\" => {\n",
			"			Some((FindInFrame_Event, payload()))\n",
			"		},\n",
			"		_ => None,\n",
			"	}\n",
			"}\n",
			"fn f() -> Option<()> {\n",
			"	let (Event, Payload) = Event_Of(\"x\")?;\n",
			"	handle.emit(Event, &Payload);\n",
			"	Some(())\n",
			"}\n",
		),
		"Webview.rs",
		&Events,
	)
	.expect("the option-helper fixture parses");

	let Names:Vec<&str> =
		Option_Helper.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://webview/findInFrame"]);

	let Narrowed = SkyChannel::Extract::Rust(
		concat!(
			"//! Emits `sky://webview/<suffix>` for `setTitle` and `setHtml`.\n",
			"fn f() {\n",
			"	let Name = format!(\"sky://webview/{}\", Suffix);\n",
			"	handle.emit(&Name, payload);\n",
			"}\n",
		),
		"WebviewLifecycle.rs",
		&Events,
	)
	.expect("the suffix fixture parses");

	let Names:Vec<&str> =
		Narrowed.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec!["sky://webview/setTitle", "sky://webview/set-html"]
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

	let Emits = SkyChannel::Extract::Rust(&Dispatch, "DispatchMatch.rs", &[])
		.expect("the dispatch file parses");

	assert!(
		Emits.iter().any(|Each| Each.Name == "sky://storage/changed"),
		"the storage change emit is read from its call site (got {} emits)",
		Emits.len()
	);
}

/// The channel-event bridge rows resolve SkyEvent variants to wires and
/// validate against the channel registry and the Mountain emit set.
#[test]
fn Channel_Event_Bridge() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let LandRoot =
		Root.parent().and_then(|Each| Each.parent()).expect("land root");

	let Output = LibraryMaintain::Codegen::Sync::SkyChannel::Fn(LandRoot)
		.expect("the sky channels render");

	let Rows = LibraryMaintain::Codegen::Sync::ChannelEvent::Rows(
		LandRoot,
		&Output.Channels,
	)
	.expect("the channel-event rows derive");

	let Row = |Channel:&str, Event:&str| {
		Rows.iter()
			.find(|Each| Each.Channel == Channel && Each.Event == Event)
			.unwrap_or_else(|| panic!("missing row {Channel}::{Event}"))
	};

	assert_eq!(
		Row("configuration", "onDidChangeConfiguration").Wire,
		"sky://configuration/changed",
		"configuration event resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("localPty", "onProcessReady").Wire,
		"sky://terminal/create",
		"localPty ready row resolves to the terminal create wire"
	);

	assert_eq!(
		Row("workspaces", "onDidChangeWorkspaceFolders").Wire,
		"sky://workspaces/changed",
		"workspaces event resolves through the SkyEvent table"
	);

	assert_eq!(
		Row("localPty", "onProcessData").Variant,
		"TerminalData",
		"the authored variant binding is carried on the derived row"
	);
}
