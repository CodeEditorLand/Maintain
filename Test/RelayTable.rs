//! # LibraryMaintain::Test::RelayTable: Cocoon Relay's hand-authored table resolves
//!
//! ## Contract
//!
//! - `Method_Table_Resolves`: reads `Cocoon/Source/Protocol/Relay.ts`'s
//!   `MethodTable` (67 entries) and validates every key against
//!   `Cocoon/Configuration/Generated/MainContext.ts` (89 shapes / 565 methods)
//!   and every value against Common's `DefineChannels!` wires, Mountain's
//!   generated `EffectClaims::Rows` and Mountain's explicit `Routes` static.
//! - `MUST` assert all 67 entries are read, every value resolves (`Dangling`
//!   empty), and every unresolved key is one of the hand-authored keys the
//!   generated MainContext does not declare yet (`$showInputBox`, `$show`,
//!   `$resize`, `$showTextDocument`, `$saveAs`); the unresolved list is
//!   printed, never hidden.
//! - The five unresolved keys are verified legacy/upstream-only spellings:
//!   Rest's `proxies.json`/`schemas.json` (`extHost.protocol.ts`) do not
//!   declare `MainThreadOutputServiceShape.$show`,
//!   `MainThreadQuickOpenShape.$showInputBox`,
//!   `MainThreadTerminalServiceShape.$resize`,
//!   `MainThreadTextEditorsShape.$showTextDocument` or
//!   `MainThreadWorkspaceShape.$saveAs`, and the compiled Rest ext-host
//!   protocol has no such methods, so they cannot resolve against the generated
//!   `MainContext`; their wire values still resolve against Mountain's
//!   route/claim vocabulary, so the table keeps them as forward mappings
//!   instead of deleting them.
//! - `MUST` assert `Resolved + Unresolved == 67`, at least 62 keys resolve, and
//!   the generated table is non-vacuous (89 shapes, 565 methods).
//! - `Fallback_Matches_RelayMethod`: for every table entry, `Fallback` returns
//!   the mapped wire with and without the `ExtHostRPC/` prefix; the `$scm:`,
//!   `<Shape>.<name>` and stripped fallbacks match the cases
//!   `Cocoon/Test/Relay.test.ts` asserts.
//! - `Unknown_Key_Is_Reported`: a synthetic entry absent from `MainContext` is
//!   reported in `Unresolved`, not resolved.
//! - `MUST` fail when Relay.ts, MainContext.ts, Channel.rs, EffectClaims.rs or
//!   Dispatcher.rs cannot be read or parsed; no silent skip.
//!
//! ## Limits
//!
//! - Reads source at test time; does not execute `RelayMethod` or
//!   `RelayParameters`.
//! - Does not read Rest's `Target/Protocol.json` or Water's `Target`; the
//!   generated `MainContext.ts` is the only protocol fact read.
//! - Does not validate `MethodTable` keys against Rest facts beyond the
//!   generated table at test time, so the five hand-authored keys are still
//!   reported rather than proven absent here; they were checked statically
//!   against Rest's `proxies.json`/`schemas.json` and the compiled ext-host
//!   protocol when the table was audited.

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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;

/// The hand-authored keys the generated MainContext does not declare.
///
/// All five are absent from Rest's `proxies.json`/`schemas.json` and from the
/// compiled ext-host protocol (see the module contract); they stay listed
/// because their wire mappings are valid Mountain routes, not because the
/// generated table is expected to grow them.
const KnownUnresolved:&[&str] = &[
	"MainThreadQuickOpenShape/$showInputBox",
	"MainThreadOutputServiceShape/$show",
	"MainThreadTerminalServiceShape/$resize",
	"MainThreadTextEditorsShape/$showTextDocument",
	"MainThreadWorkspaceShape/$saveAs",
];

/// Read one source file, failing loudly when it is absent.
fn Read(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

/// The repository root of the Maintain package.
fn Root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn Method_Table_Resolves() {
	let Base = Root();

	let RelayText = Read(&Base.join("../Cocoon/Source/Protocol/Relay.ts"));

	let ContextText =
		Read(&Base.join("../Cocoon/Configuration/Generated/MainContext.ts"));

	let ChannelText =
		Read(&Base.join("../Common/Configuration/Source/IPC/Channel.rs"));

	let ClaimsText = Read(
		&Base.join("../Mountain/Configuration/Generated/Rest/EffectClaims.rs"),
	);

	let RoutesText = Read(&Base.join(
		"../Mountain/Configuration/Source/RPC/CocoonService/GenericRequest/Dispatcher.rs",
	));

	let Table = Relay::Table::Fn(&RelayText, "Cocoon/Source/Protocol/Relay.ts")
		.expect("Relay.ts MethodTable extracts");

	let Context = Relay::MainContext::Fn(
		&ContextText,
		"Cocoon/Configuration/Generated/MainContext.ts",
	)
	.expect("MainContext.ts extracts");

	let Channel = Relay::Channel::Fn(
		&ChannelText,
		"Common/Configuration/Source/IPC/Channel.rs",
	)
	.expect("Channel.rs wires extract");

	let Claims = Relay::Claims::Fn(
		&ClaimsText,
		"Mountain/Configuration/Generated/Rest/EffectClaims.rs",
	)
	.expect("EffectClaims.rs claims extract");

	let Routes = Relay::Routes::Fn(
		&RoutesText,

		"Mountain/Configuration/Source/RPC/CocoonService/GenericRequest/Dispatcher.rs",
	)
	.expect("Dispatcher.rs routes extract");

	let Vocabulary = Relay::Vocabulary::Fn(Channel, Claims, Routes);

	let Report = Relay::Validate(&Table, &Context, &Vocabulary);

	println!(
		"relay_entries={} resolved={} unresolved={} dangling={} shapes={} \
		 methods={} channel_wires={} claims={} routes={}",
		Table.Entry.len(),
		Report.Resolved.len(),
		Report.Unresolved.len(),
		Report.Dangling.len(),
		Context.Shapes.len(),
		Context.Methods,
		Vocabulary.Channel.len(),
		Vocabulary.Claims.len(),
		Vocabulary.Routes.len(),
	);

	if !Report.Unresolved.is_empty() {
		println!(
			"Unresolved MethodTable keys (reported, not guessed): {:?}",
			Report.Unresolved
		);
	}

	// Non-vacuous extraction guards.
	assert_eq!(
		Table.Entry.len(),
		67,
		"expected 67 MethodTable entries, read {}",
		Table.Entry.len()
	);

	assert_eq!(
		Context.Shapes.len(),
		89,
		"expected 89 MainContext shapes, read {}",
		Context.Shapes.len()
	);

	assert_eq!(
		Context.Methods, 565,
		"expected 565 MainContext method rows, read {}",
		Context.Methods
	);

	assert!(
		!Vocabulary.Channel.is_empty(),
		"no DefineChannels! wires read from Channel.rs"
	);

	assert!(!Vocabulary.Claims.is_empty(), "no EffectClaims::Rows claims read");

	assert!(
		!Vocabulary.Routes.is_empty(),
		"no explicit Routes keys read from Dispatcher.rs"
	);

	// Every key is either resolved or explicitly reported.
	assert_eq!(
		Report.Resolved.len() + Report.Unresolved.len(),
		Table.Entry.len(),
		"validation did not classify every MethodTable entry"
	);

	assert!(
		Report.Resolved.len() >= 62,
		"only {} MethodTable keys resolve against MainContext (at least 62 \
		 expected)",
		Report.Resolved.len()
	);

	assert!(
		Report
			.Resolved
			.iter()
			.any(|Each| Each.as_str() == "MainThreadFileSystemShape/$readFile"),
		"MainThreadFileSystemShape/$readFile did not resolve"
	);

	assert!(
		Report.Resolved.iter().any(|Each| {
			Each.as_str() == "MainThreadTreeViewsShape/$resolveDropFileData"
		}),
		"MainThreadTreeViewsShape/$resolveDropFileData did not resolve"
	);

	// Every value resolves against the Mountain wire vocabulary.
	assert!(
		Report.Dangling.is_empty(),
		"{} MethodTable values resolve to no Mountain wire vocabulary: {:?}",
		Report.Dangling.len(),
		Report.Dangling
	);

	assert_eq!(
		Report.Evidence.len(),
		Table.Entry.len(),
		"every table value must carry one vocabulary proof"
	);

	// No new unresolved key may appear beyond the known hand-authored list.
	let Unexpected:Vec<&String> = Report
		.Unresolved
		.iter()
		.filter(|Each| !KnownUnresolved.contains(&Each.as_str()))
		.collect();

	assert!(
		Unexpected.is_empty(),
		"{} MethodTable keys are absent from MainContext and not on the known \
		 hand-authored list: {:?}",
		Unexpected.len(),
		Unexpected
	);

	// Vocabulary source proofs: an explicit route, a generated claim, a
	// channel wire and a generated output claim.
	assert_eq!(
		Vocabulary.Resolve("fs.readFile"),
		Some("Route:fs.readFile".to_string())
	);

	assert_eq!(
		Vocabulary.Resolve("UserInterface.ShowOpenDialog"),
		Some("Channel:UserInterface.ShowOpenDialog".to_string())
	);

	assert_eq!(
		Vocabulary.Resolve("output.show"),
		Some("Claim:WindowUI:output.show:Exact".to_string())
	);

	let TreeProof = Report
		.Evidence
		.iter()
		.find(|(Key, _)| {
			Key.as_str() == "MainThreadTreeViewsShape/$resolveDropFileData"
		})
		.map(|(_, Proof)| Proof.as_str());

	assert!(
		TreeProof
			.map(|Proof| Proof.starts_with("Claim:TreeView:$tree:"))
			.unwrap_or(false),
		"$tree:resolveDropFileData did not resolve through the TreeView \
		 prefix claim: {TreeProof:?}"
	);

	// The unresolved set, if present, is the known hand-authored set.
	for Key in KnownUnresolved {
		assert!(
			Report.Unresolved.iter().any(|Each| Each.as_str() == *Key)
				|| Report.Resolved.iter().any(|Each| Each.as_str() == *Key),
			"{Key} is neither resolved nor reported unresolved"
		);
	}
}

#[test]
fn Fallback_Matches_RelayMethod() {
	let RelayText = Read(&Root().join("../Cocoon/Source/Protocol/Relay.ts"));

	let Table = Relay::Table::Fn(&RelayText, "Cocoon/Source/Protocol/Relay.ts")
		.expect("Relay.ts MethodTable extracts");

	// Every mapped entry returns its wire with both surface spellings.
	for Each in &Table.Entry {
		let WithPrefix = format!("ExtHostRPC/{}", Each.Shape);

		assert_eq!(
			Relay::Fallback(&Table, &WithPrefix, &Each.Method),
			Each.Wire,
			"Fallback({WithPrefix}, {}) did not return the mapped wire",
			Each.Method
		);

		assert_eq!(
			Relay::Fallback(&Table, &Each.Shape, &Each.Method),
			Each.Wire,
			"Fallback({}, {}) did not return the mapped wire",
			Each.Shape,
			Each.Method
		);
	}

	// The cases Cocoon/Test/Relay.test.ts asserts, in the same order.
	let Cases:&[(&str, &str, &str)] = &[
		(
			"ExtHostRPC/MainThreadDiaglogsShape",
			"$showOpenDialog",
			"UserInterface.ShowOpenDialog",
		),
		(
			"ExtHostRPC/MainThreadDiaglogsShape",
			"$showSaveDialog",
			"UserInterface.ShowSaveDialog",
		),
		(
			"ExtHostRPC/MainThreadQuickOpenShape",
			"$showInputBox",
			"UserInterface.ShowInputBox",
		),
		(
			"ExtHostRPC/MainThreadCommandsShape",
			"$executeCommand",
			"executeCommand",
		),
		("ExtHostRPC/MainThreadWorkspaceShape", "$saveAll", "saveAll"),
		(
			"ExtHostRPC/MainThreadMessageServiceShape",
			"$showMessage",
			"showMessage",
		),
		(
			"ExtHostRPC/MainThreadTextEditorsShape",
			"$tryShowTextDocument",
			"showTextDocument",
		),
		(
			"ExtHostRPC/MainThreadWorkspaceShape",
			"$startFileSearch",
			"findFiles",
		),
		(
			"ExtHostRPC/MainThreadWorkspaceShape",
			"$startTextSearch",
			"findTextInFiles",
		),
		(
			"ExtHostRPC/MainThreadSCMShape",
			"$registerSourceControl",
			"$scm:registerSourceControl",
		),
		(
			"ExtHostRPC/MainThreadQuickDiffShape",
			"$registerQuickDiffProvider",
			"$scm:registerQuickDiffProvider",
		),
		(
			"ExtHostRPC/MainThreadTerminalServiceShape",
			"$createTerminal",
			"$terminal:create",
		),
		("ExtHostRPC/MainThreadTerminalServiceShape", "$show", "Terminal.Show"),
		(
			"ExtHostRPC/MainThreadTreeViewsShape",
			"$registerTreeViewDataProvider",
			"$tree:register",
		),
		("ExtHostRPC/MainThreadTreeViewsShape", "$reveal", "tree.reveal"),
		(
			"ExtHostRPC/MainThreadWebviewsShape",
			"$postMessage",
			"webview.postMessage",
		),
		(
			"ExtHostRPC/MainThreadWebviewViewsShape",
			"$registerWebviewViewProvider",
			"webview.registerView",
		),
		("ExtHostRPC/MainThreadStatusBarShape", "$setEntry", "$statusBar:set"),
		(
			"ExtHostRPC/MainThreadOutputServiceShape",
			"$register",
			"output.create",
		),
		("ExtHostRPC/MainThreadFileSystemShape", "$readFile", "fs.readFile"),
		("ExtHostRPC/MainThreadWorkspaceShape", "$save", "Workspace.Save"),
		(
			"ExtHostRPC/MainThreadConfigurationShape",
			"$updateConfigurationOption",
			"Configuration.Update",
		),
		(
			"ExtHostRPC/MainThreadQuickOpenShape",
			"$show",
			"MainThreadQuickOpenShape.show",
		),
		(
			"ExtHostRPC/MainThreadDiagnosticsShape",
			"$clear",
			"MainThreadDiagnosticsShape.clear",
		),
		("ExtHostRPC/MainThreadWindowShape", "plain", "plain"),
	];

	for (Surface, Method, Expected) in Cases {
		assert_eq!(
			Relay::Fallback(&Table, Surface, Method),
			*Expected,
			"Fallback({Surface}, {Method}) did not match RelayMethod"
		);
	}

	// The two fallback sets the table was extracted beside.
	assert!(Table.ScmSurfaces.contains("MainThreadSCMShape"));

	assert!(Table.ScmSurfaces.contains("MainThreadQuickDiffShape"));

	assert_eq!(
		Table.ScmSurfaces.len(),
		2,
		"expected two SCM surfaces, read {:?}",
		Table.ScmSurfaces
	);

	let Ambiguous = [
		"show",
		"dispose",
		"reveal",
		"register",
		"close",
		"update",
		"clear",
		"refresh",
		"postMessage",
		"setHtml",
		"setOptions",
		"setTitle",
		"setMessage",
		"setBadge",
	];

	assert_eq!(
		Table.Ambiguous.len(),
		Ambiguous.len(),
		"expected {} ambiguous names, read {:?}",
		Ambiguous.len(),
		Table.Ambiguous
	);

	for Name in Ambiguous {
		assert!(
			Table.Ambiguous.contains(Name),
			"ambiguous name `{Name}` was not extracted"
		);
	}
}

#[test]
fn Unknown_Key_Is_Reported() {
	let Table = Relay::Table::Struct {
		Entry:vec![Relay::Entry::Struct {
			Key:"MainThreadMissingShape/$missing".to_string(),

			Method:"$missing".to_string(),

			Shape:"MainThreadMissingShape".to_string(),

			Wire:"fs.readFile".to_string(),
		}],

		ScmSurfaces:BTreeSet::new(),

		Ambiguous:BTreeSet::new(),
	};

	let Context =
		Relay::MainContext::Struct { Methods:0, Shapes:BTreeMap::new() };

	let mut Routes:BTreeSet<String> = BTreeSet::new();

	Routes.insert("fs.readFile".to_string());

	let Vocabulary = Relay::Vocabulary::Struct {
		Channel:BTreeSet::new(),

		Claims:Vec::new(),

		Routes,
	};

	let Report = Relay::Validate(&Table, &Context, &Vocabulary);

	assert!(Report.Resolved.is_empty());

	assert_eq!(
		Report.Unresolved,
		vec!["MainThreadMissingShape/$missing".to_string()]
	);

	assert!(Report.Dangling.is_empty());

	assert_eq!(Report.Evidence.len(), 1);

	assert_eq!(Report.Evidence[0].1, "Route:fs.readFile".to_string());
}
