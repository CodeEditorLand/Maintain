//! # LibraryMaintain::Test::Knowledge::ExtractorEnvironment: the Derive extractors read pinned source
//!
//! ## Contract
//!
//! - Each test reads a real pinned module (under
//!   `Dependency/Microsoft/Dependency/Editor/src` or a Land Rust table) and
//!   asserts a known row the Derive extractor must produce: `Command`,
//!   `Registration`, `Diff`, `Runtime`, `Track`, `Handler` and
//!   `Channel::Call`/`Closure`.
//! - Where a `//! Limits` entry names a form the extractor does not read and
//!   that form exists in the pinned source, the test asserts the rows that ARE
//!   found and records the missed form in an ignored test whose comment names
//!   the limit, so the blind spot stays visible instead of silently partial.
//! - Synthetic fixtures pin the output rows and receipt counts each extractor
//!   produces, including the documented omissions; real pinned sources assert
//!   extracted rows and invariants rather than raw source counts.
//!
//! ## Limits
//!
//! - Asserts representative rows, not every row of each table.
//! - Ignored tests document current blind spots; they fail if run until the
//!   extractor handles the named form.
//!
//! Because: a fixture written against a remembered shape passes while the real
//! file yields partial data; reading the pinned source makes a blind spot fail
//! a test instead of producing a silently partial fact set.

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
	Channel::Extract as ChannelExtract,
	Command::Extract as CommandExtract,
	Define::Extract as DefineExtract,
	Diff::Extract as DiffExtract,
	Discard::Extract as DiscardExtract,
	Handler::Extract as HandlerExtract,
	Registration::Extract as RegistrationExtract,
	Runtime::{Extract as RuntimeExtract, Resolve},
	SkyChannel::Extract as SkyChannelExtract,
	Stub::Extract as StubExtract,
	Track::{Extract as TrackExtract, Project::Predicate},
};

/// The crate root (`Element/Maintain`).
fn Root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// The Land root (`../..` from the crate root).
fn LandRoot() -> PathBuf {
	Root()
		.parent()
		.and_then(|Each| Each.parent())
		.expect("land root")
		.to_path_buf()
}

/// Read one pinned Editor module relative to `src/`.
fn Pinned(Relative:&str) -> String {
	std::fs::read_to_string(
		Root()
			.join("../../Dependency/Microsoft/Dependency/Editor/src")
			.join(Relative),
	)
	.expect("the pinned Editor source is readable")
}

/// Read one Land module relative to the Land root.
fn Land(Relative:&str) -> String {
	std::fs::read_to_string(LandRoot().join(Relative))
		.expect("the pinned Land source is readable")
}

/// The pinned action module yields its command, menu contribution and the
/// registrar calls its contract does not classify.
#[test]
fn Command_Pinned_WindowActions() {
	let Text = Pinned("vs/workbench/browser/actions/windowActions.ts");

	let Found = CommandExtract::Fn(&Text, "windowActions.ts")
		.expect("the module is extracted");

	let Command = "workbench.action.toggleConfirmBeforeClose";

	assert!(
		Found
			.Registration
			.iter()
			.any(|Each| Each.Kind == "Command" && Each.Command == Command),
		"the registration is read as a command"
	);

	assert!(
		Found.Contribution.iter().any(|Each| {
			Each.Menu == "MenubarFileMenu"
				&& Each.Command == Command
				&& Each.Group.as_deref() == Some("z_ConfirmClose")
		}),
		"the menu contribution keeps its group and its command apart"
	);

	assert!(
		Found.Contribution.iter().all(|Each| Each.Command != "z_ConfirmClose"),
		"a group name is never read as a command"
	);

	assert!(
		Found
			.Registration
			.iter()
			.all(|Each| { Each.Kind == "Command" || Each.Kind == "Alias" }),
		"every registration row comes from a classified registrar"
	);

	// Documented limit: registrar functions outside the three names are not
	// classified. A top-level member call lands in `Unresolved`, never in
	// `Registration`; the two keybinding rules in this file are surfaced
	// there rather than silently dropped.
	assert_eq!(
		Found
			.Unresolved
			.iter()
			.filter(|Each| {
				Each.as_str()
					== "KeybindingsRegistry.registerCommandAndKeybindingRule"
			})
			.count(),
		2,
		"both keybinding registrar calls are reported as unresolved"
	);

	assert!(
		Found.Unresolved.iter().any(|Each| {
			Each.contains("MenuRegistry.appendMenuItem")
				&& Each.contains("no resolvable command id")
		}),
		"the submenu entry without a command is reported as unresolved"
	);
}

/// Derive::Command::Extract Limits: it does not classify registrar functions
/// outside `registerCommand` / `registerCommandAlias` / `appendMenuItem` and
/// does not resolve an identifier identity. `windowActions.ts` calls
/// `KeybindingsRegistry.registerCommandAndKeybindingRule` twice (lines 484 and
/// 494) with a `const` `id`; those calls are in `Unresolved` and no
/// `Registration` row names them.
#[test]
#[ignore = "Derive::Command::Extract Limits: registerCommandAndKeybindingRule is not classified"]
fn Command_Keybinding_Registrars_Are_Not_Read() {
	assert!(
		CommandExtract::Fn(
			&Pinned("vs/workbench/browser/actions/windowActions.ts"),
			"windowActions.ts"
		)
		.expect("the module is extracted")
		.Registration
		.iter()
		.any(|Each| {
			Each.Command
				== "workbench.action.quickOpenNavigateNextInRecentFilesPicker"
		}),
		"the keybinding rule's id would be read when the registrar is classified and the const resolved"
	);
}

/// The pinned service modules yield their registrations and their bindings;
/// the `services.set` calls inside the telemetry `if` block are counted as
/// missing candidates rather than silently presented as full coverage.
#[test]
fn Registration_Pinned_Services() {
	let Text = Pinned("vs/workbench/api/common/extHost.common.services.ts");

	let Records = RegistrationExtract::Fn(&Text, "extHost.common.services.ts")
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

	let Receipt =
		RegistrationExtract::Receipt(&Text, "extHost.common.services.ts")
			.expect("the pass is counted");

	assert!(Receipt.Recognized >= 30);
	assert_eq!(Receipt.Candidate, Receipt.Recognized);
	assert_eq!(Receipt.Unsupported, 0);
	assert!(Records.iter().all(|Each| Each.Kind == "Singleton"));

	let Server = Pinned("vs/server/node/serverServices.ts");

	let Bindings = RegistrationExtract::Fn(&Server, "serverServices.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Implementation == "fileService"
				&& Each.Kind == "Collection"
				&& Each.Lifecycle == "Instance"
		}),
		"a services.set binding is a collection edge with an instance lifecycle"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IProductService"
				&& Each.Implementation == "productService"
				&& Each.Kind == "Collection"
		}),
		"the first services.set binding is read"
	);

	assert!(Bindings.iter().all(|Each| Each.Kind == "Collection"));

	let ServerReceipt =
		RegistrationExtract::Receipt(&Server, "serverServices.ts")
			.expect("the pass is counted");

	assert_eq!(
		ServerReceipt.Unsupported,
		ServerReceipt.Candidate - ServerReceipt.Recognized,
		"the receipt's unsupported count is the difference"
	);

	// Documented limit: registrations are read from top-level expression
	// statements and function bodies, not from nested `if` blocks or other
	// forms the extractor does not classify; the receipt counts the unread
	// sites rather than hiding them.
	assert!(
		ServerReceipt.Unsupported > 0,
		"serverServices.ts carries registrations the extractor cannot read"
	);

	// Documented limit: registrations are read from top-level expression
	// statements and function bodies, not from nested `if` blocks. The two
	// telemetry bindings at lines 214 and 216 are omitted from both Records
	// and Candidate, so the receipt undercounts the source's call sites.
	assert_eq!(
		ServerReceipt.Recognized as usize,
		Bindings.len(),
		"the receipt's recognized count agrees with the records it produced"
	);

	assert!(
		(ServerReceipt.Candidate as usize) >= Bindings.len(),
		"every recognized binding is counted as a candidate"
	);

	assert!(
		!Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"the telemetry bindings inside the if/else block are omitted"
	);
}

/// Derive::Registration::Extract Limits: it walks top-level expression
/// statements and function bodies but not `if`/`else` blocks. A synthetic
/// module with a `services.set` inside an `if` block shows the binding would be
/// read once the block is walked.
#[test]
#[ignore = "Derive::Registration::Extract Limits: if/else bindings are not walked"]
fn Registration_Telemetry_Bindings_Inside_If() {
	let Text = concat!(
		"services.set(IFileService, fileService);\n",
		"if (supportsTelemetry()) {\n",
		"	services.set(IServerTelemetryService, telemetryService);\n",
		"}\n",
	);

	let Bindings = RegistrationExtract::Fn(Text, "Fixture.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings
			.iter()
			.any(|Each| Each.Service == "IServerTelemetryService"),
		"the if-block binding would be read once if/else blocks are walked"
	);

	assert_eq!(Bindings.len(), 2, "both services.set calls become records");

	let Receipt = RegistrationExtract::Receipt(Text, "Fixture.ts")
		.expect("the pass is counted");

	assert_eq!(
		Receipt.Candidate, 2,
		"every services.set call is a candidate"
	);

	assert_eq!(Receipt.Recognized, 2);

	assert_eq!(Receipt.Unsupported, 0);
}

/// A synthetic module shows the current registration pass: top-level and
/// function-body bindings are read, an `if`-block binding is omitted from both
/// records and candidates, and an unreadable implementation counts as
/// unsupported.
#[test]
fn Registration_Synthetic_If_Block_Is_Omitted() {
	let Text = concat!(
		"services.set(IFileService, fileService);\n",
		"export function Setup() {\n",
		"	registerSingleton(ILoggerService, LoggerService, \
		 InstantiationType.Delayed);\n",
		"	if (supportsTelemetry()) {\n",
		"		services.set(IServerTelemetryService, telemetryService);\n",
		"	}\n",
		"}\n",
		"services.set(IUnreadable, makeService());\n",
	);

	let Bindings = RegistrationExtract::Fn(Text, "Fixture.ts")
		.expect("the fixture is extracted");

	assert_eq!(
		Bindings.len(),
		2,
		"the top-level and function-body bindings are read"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Kind == "Collection"
				&& Each.Lifecycle == "Instance"
		}),
		"a top-level services.set binding is a collection edge"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "ILoggerService"
				&& Each.Kind == "Singleton"
				&& Each.Lifecycle == "Delayed"
		}),
		"a function-body registerSingleton keeps its lifecycle"
	);

	assert!(
		!Bindings
			.iter()
			.any(|Each| Each.Service == "IServerTelemetryService"),
		"the if-block binding is omitted"
	);

	let Receipt = RegistrationExtract::Receipt(Text, "Fixture.ts")
		.expect("the fixture is counted");

	assert_eq!(
		Receipt.Candidate, 3,
		"every registration-shaped call is a candidate"
	);

	assert_eq!(Receipt.Recognized, 2, "two calls produce records");

	assert_eq!(
		Receipt.Unsupported, 1,
		"the unreadable implementation is unsupported"
	);
}

/// The pinned factory yields exactly its four selectable realizations through
/// the `satisfies` wrapper.
#[test]
fn Diff_Pinned_LinesDiffComputers() {
	let Text = Pinned("vs/editor/common/diff/linesDiffComputers.ts");

	let Records = DiffExtract::Fn(&Text, "linesDiffComputers.ts")
		.expect("the factory is extracted");

	let Names:Vec<&str> =
		Records.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec![
			"getLegacy",
			"getDefault",
			"getAdvancedExternal",
			"getAdvancedWasm"
		],
		"the factory names four selectable realizations, in source order"
	);

	assert!(
		Records.iter().all(|Each| Each.Expression == "Arrow"),
		"every member is a thunk, so selection is deferred to the caller"
	);

	assert!(
		Text.contains("satisfies Record<string"),
		"the pinned initializer is wrapped in satisfies, which the extractor unwraps"
	);

	let Receipt = DiffExtract::Receipt(&Text, "linesDiffComputers.ts")
		.expect("the pass is counted");

	assert_eq!(Receipt.Candidate, 4);

	assert_eq!(Receipt.Recognized, 4);

	assert_eq!(Receipt.Unsupported, 0);
}

/// The pinned dispatcher and domain modules yield the ordered domains, the
/// exact and prefix predicates of non-`match` `Matches` bodies, and the
/// `Other` form for an unclassified predicate.
#[test]
fn Track_Pinned_Dispatcher() {
	let Root = Root().join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Domains = TrackExtract::Fn(&Root).expect("the dispatcher is extracted");

	assert_eq!(Domains.len(), 29, "the dispatcher tries 29 domains");

	assert_eq!(Domains[0].Name, "Shim");

	assert_eq!(Domains[1].Name, "FileSystem");

	assert_eq!(Domains[15].Name, "UserInterface");

	assert_eq!(Domains[16].Name, "WindowUI");

	assert_eq!(Domains[27].Name, "Authentication");

	assert_eq!(Domains[28].Name, "MainThread");

	// The Keybinding predicate resolves through
	// `EffectClaims::Claims("Keybinding")` (generated claims table), not a
	// literal `Exact("Keybinding.GetResolved")`; the operation arm is still
	// read from the match.
	assert!(
		Domains
			.iter()
			.find(|Each| Each.Name == "Keybinding")
			.expect("Keybinding is a domain")
			.Operation
			.contains(&"Keybinding.GetResolved".to_string())
	);

	assert_eq!(
		Domains
			.iter()
			.find(|Each| Each.Name == "FileWatcher")
			.expect("FileWatcher is a domain")
			.Operation
			.len(),
		7,
		"seven arms are implemented"
	);

	// `Matches` resolves through `EffectClaims::Claims("FileWatcher")`, so the
	// extractor sees no literal claims: every implemented arm is reported
	// `Unclaimed` and none `Unimplemented`.
	let Selection = TrackExtract::Compare(&Domains)
		.into_iter()
		.find(|Each| Each.Domain == "FileWatcher")
		.expect("FileWatcher has a selection");

	assert_eq!(
		Selection.Unimplemented.len(),
		0,
		"no literal claims are visible through the claims table"
	);

	assert_eq!(
		Selection.Unclaimed.len(),
		7,
		"every implemented FileWatcher arm is unclaimed through the claims \
		 table"
	);

	// `Matches` now resolves through `EffectClaims::Claims(...)` for every
	// domain, so no literal `Exact("$gitExec")` / `Prefix("grove:")` predicate
	// is visible; the claims table owns the predicate.
	let Git = Domains
		.iter()
		.find(|Each| Each.Name == "Git")
		.expect("Git is a domain");

	assert!(
		!Git.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Exact(_))),
		"a claims-table predicate is not a literal Exact"
	);

	assert!(
		!Domains
			.iter()
			.find(|Each| Each.Name == "Grove")
			.expect("Grove is a domain")
			.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Prefix(_))),
		"a claims-table predicate is not a literal Prefix"
	);

	// Documented limit: an unclassified form becomes `Other`, never a prefix.
	let Shim = Domains
		.iter()
		.find(|Each| Each.Name == "Shim")
		.expect("Shim is a domain");

	assert!(
		Shim.Predicate
			.iter()
			.any(|Each| matches!(Each, Predicate::Enum::Other(_))),
		"Gate::Enabled::Fn() is an unclassified predicate and becomes Other"
	);

	assert!(
		Shim.Predicate
			.iter()
			.all(|Each| !matches!(Each, Predicate::Enum::Prefix(_))),
		"an unclassified form is never guessed as a prefix"
	);
}

/// The pinned SideCar cache yields every key, sorted by architecture and
/// major, with the `v` prefix stripped.
#[test]
fn Runtime_Pinned_Cache() {
	let Text = Land("Element/SideCar/Cache.json");

	let Entries =
		RuntimeExtract::Fn(&Text, "Cache.json").expect("the cache is parsed");

	assert_eq!(Entries.len(), 45, "five architectures times nine majors");

	assert!(
		Entries
			.iter()
			.all(|Each| !Each.Arch.is_empty() && !Each.Version.is_empty()),
		"every cache key yields an architecture and version"
	);

	let mut Keys:Vec<(&str, u32)> =
		Entries.iter().map(|Each| (Each.Arch.as_str(), Each.Major)).collect();

	Keys.sort();

	Keys.dedup();

	assert_eq!(
		Keys.len(),
		Entries.len(),
		"each architecture/major pair is read once"
	);

	assert!(
		Entries.iter().all(|Each| !Each.Version.starts_with('v')),
		"the leading v is stripped from every version"
	);

	assert!(
		Entries.windows(2).all(|Pair| {
			let (Left, Right) = (&Pair[0], &Pair[1]);

			Left.Arch < Right.Arch
				|| (Left.Arch == Right.Arch && Left.Major < Right.Major)
		}),
		"entries are sorted by architecture then major"
	);

	assert!(
		Entries.iter().any(|Each| {
			Each.Arch == "aarch64-apple-darwin"
				&& Each.Major == 24
				&& Each.Version == "24.24.0"
		}),
		"the local architecture has a v24 entry"
	);

	assert!(
		Entries.iter().any(|Each| {
			Each.Arch == "x86_64-pc-windows-msvc"
				&& Each.Major == 16
				&& Each.Version == "16.20.2"
		}),
		"a different architecture is read from the same cache"
	);

	let Pinned = Resolve::Fn(&Entries, "24.22.3", "aarch64-apple-darwin")
		.expect("the requirement resolves");

	assert!(!Pinned.Satisfied, "a newer patch does not satisfy an exact pin");

	assert_eq!(Pinned.Actual.as_deref(), Some("24.24.0"));
}

/// A synthetic cache shows the runtime extractor: each valid
/// `<arch>/NODE/<major>` key becomes one entry, versions lose their leading
/// `v`, invalid keys are skipped, and entries sort by architecture then major.
#[test]
fn Runtime_Synthetic_Cache_Rows() {
	let Text = r#"{"Entries":{
		"x86_64-pc-windows-msvc/NODE/16":"v16.20.2",
		"aarch64-apple-darwin/NODE/24":"v24.24.0",
		"aarch64-apple-darwin/NODE/16":"v16.20.2",
		"aarch64-apple-darwin/OTHER/18":"v18.20.8",
		"aarch64-apple-darwin/NODE/not-a-major":"v0.0.0",
		"aarch64-apple-darwin/NODE/20":24
	}}"#;

	let Entries =
		RuntimeExtract::Fn(Text, "Fixture.json").expect("the fixture is parsed");

	assert_eq!(
		Entries.len(),
		3,
		"only the three valid string entries are read"
	);

	assert_eq!(
		Entries
			.iter()
			.map(|Each| {
				(Each.Arch.as_str(), Each.Major, Each.Version.as_str())
			})
			.collect::<Vec<_>>(),
		vec![
			("aarch64-apple-darwin", 16, "16.20.2"),
			("aarch64-apple-darwin", 24, "24.24.0"),
			("x86_64-pc-windows-msvc", 16, "16.20.2"),
		],
		"entries sort by architecture then major and the leading v is stripped"
	);

	let Pinned = Resolve::Fn(&Entries, "24.24.0", "aarch64-apple-darwin")
		.expect("the requirement resolves");

	assert!(Pinned.Satisfied, "an exact pin matches the cached version");

	assert_eq!(Pinned.Actual.as_deref(), Some("24.24.0"));
}

/// The pinned ARRT handler yields its export, module path, path-derived wire
/// and vocabulary wire; the same source outside the handler tree yields no
/// row.
#[test]
fn Handler_Pinned_TextfileRead() {
	let Relative = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Model/TextfileRead.rs";

	let Text = Land(Relative);

	let Rows =
		HandlerExtract::Fn(&Text, Relative).expect("the pinned handler parses");

	assert_eq!(Rows.len(), 1, "one ARRT export Fn is read");

	assert_eq!(Rows[0].FunctionName, "Fn");

	assert_eq!(Rows[0].Module, "Model::TextfileRead");

	assert_eq!(Rows[0].WireName, "model:textfileRead");

	assert!(
		HandlerExtract::Join(
			&Text,
			Relative,
			&HandlerExtract::Wires(
				&Land("Substrate/Store/Source/Vocabulary.rs"),
				&Land("Element/Common/Configuration/Source/IPC/Channel.rs")
			)
		)
		.expect("the pinned handler parses with wires")
		.iter()
		.any(|Each| {
			Each.Module == "Model::TextfileRead"
				&& Each.FunctionName == "Fn"
				&& Each.WireName == "textFile:read"
		}),
		"the vocabulary wire replaces the path-derived wire"
	);

	// Documented limit: an ARRT export is recognised only under
	// `WindServiceHandlers/`.
	let Outside = "Element/Mountain/Configuration/Source/Model/TextfileRead.rs";

	assert!(
		HandlerExtract::Fn(&Text, Outside)
			.expect("the source parses")
			.is_empty(),
		"the same source outside the handler tree yields no ARRT row"
	);
}

/// The pinned document provider yields its call sites and their joined wires;
/// the tuple-returning helper and the test module are recorded as blind spots.
#[test]
fn Channel_Pinned_OpenDocument_Calls() {
	let Text = Land(
		"Element/Mountain/Configuration/Source/Environment/DocumentProvider/OpenDocument.rs",
	);

	let Calls = ChannelExtract::Call(&Text, "OpenDocument.rs")
		.expect("the pinned file parses");

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "OpenDocument" && Each.Variant == "DocumentsOpen"
		}),
		"the open emit inside OpenDocument is read"
	);

	assert_eq!(
		Calls.len(),
		1,
		"only the top-level function's direct call site is read"
	);

	// Documented limit: `Call` descends only into `Item::Fn` and `Item::Impl`
	// methods. `AlreadyOpenEvent` returns its call in a tuple expression and
	// the remaining two calls live in `#[cfg(test)] mod Test`; all three are
	// omitted from `Calls`.
	assert!(
		!Calls.iter().any(|Each| Each.Function == "AlreadyOpenEvent"),
		"the tuple-returning helper's call is not walked"
	);

	assert!(
		ChannelExtract::Closure(
			&LibraryMaintain::Codegen::Sync::SkyEvent::Raw(&LandRoot())
				.expect("the event table reads"),
			&Calls
		)
		.iter()
		.any(|Each| {
			Each.Function == "OpenDocument"
				&& Each.Variant == "DocumentsOpen"
				&& Each.Wire == "sky://documents/open"
		}),
		"the variant joins to the wire the event table states"
	);
}

/// Derive::Channel::Extract::Call Limits: it descends only into `Item::Fn` and
/// `Item::Impl` methods and does not walk tuple expressions or nested modules.
/// A synthetic module shows the direct call is read while the tuple-returning
/// helper and the nested test module's calls would be read once walked.
#[test]
#[ignore = "Derive::Channel::Extract Limits: tuple expressions and nested modules are not walked"]
fn Channel_Tuple_And_Test_Module_Calls_Are_Not_Read() {
	let Text = concat!(
		"fn Open() {\n",
		"	let _ = SkyEvent::Enum::DocumentsOpen.AsStr();\n",
		"}\n",
		"fn AlreadyOpenEvent() -> (&'static str, Value) {\n",
		"	(\"x\", SkyEvent::Enum::WindowShowTextDocument.AsStr())\n",
		"}\n",
		"#[cfg(test)]\n",
		"mod Test {\n",
		"	fn Run() {\n",
		"		let _ = SkyEvent::Enum::WindowShowTextDocument.AsStr();\n",
		"	}\n",
		"}\n",
	);

	let Calls =
		ChannelExtract::Call(Text, "Fixture.rs").expect("the fixture parses");

	assert!(
		Calls
			.iter()
			.any(|Each| Each.Function == "Open"
				&& Each.Variant == "DocumentsOpen"),
		"the direct call is read"
	);

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "AlreadyOpenEvent"
				&& Each.Variant == "WindowShowTextDocument"
		}),
		"the tuple-returning helper's call would be read once tuple \
		 expressions are walked"
	);

	assert!(
		Calls
			.iter()
			.any(|Each| Each.Function == "Run"
				&& Each.Variant == "WindowShowTextDocument"),
		"the nested test module's call would be read once modules are walked"
	);
}

/// The pinned Common define table yields its rows.
#[test]
fn Define_Pinned_DefineRs() {
	let Text = Land("Element/Common/Configuration/Source/Build/Define.rs");

	let Rows =
		DefineExtract::Fn(&Text, "Define.rs").expect("the table is extracted");

	assert!(
		Rows.iter().any(|Each| {
			Each.Define == "__DEV__"
				&& Each.Env == "NODE_ENV"
				&& Each.Kind == "Dev"
		}),
		"the __DEV__ row is read"
	);

	assert!(Rows.len() >= 3, "the whole table is read (got {})", Rows.len());
}

/// The pinned stub table is empty and accepted.
#[test]
fn Stub_Pinned_ChannelStub() {
	let Text = Land("Element/Common/Configuration/Source/IPC/ChannelStub.rs");

	let Rows = StubExtract::Fn(&Text, "ChannelStub.rs")
		.expect("the stub table parses");

	assert!(
		Rows.is_empty(),
		"the authored stub table is empty (got {})",
		Rows.len()
	);
}

/// The pinned discard ack yields its reason.
#[test]
fn Discard_Pinned_ProgressReport() {
	let Relative = "Element/Mountain/Configuration/Source/IPC/\
	                WindServiceHandlers/UI/ProgressReport.rs";

	let Text = Land(Relative);

	let Rows =
		DiscardExtract::Fn(&Text, Relative).expect("the pinned file parses");

	assert!(
		Rows.iter().any(|Each| Each.Reason == "UI:ProgressReport"),
		"the ack reason is read: {Rows:?}"
	);
}

/// The pinned channel registry yields its wires and route metadata.
#[test]
fn Channel_Table_Pinned_ChannelRs() {
	let Text = Land("Element/Common/Configuration/Source/IPC/Channel.rs");

	let Events = ChannelExtract::Fn(&Text, "Channel.rs", "DefineChannels")
		.expect("the table is extracted");

	assert!(
		Events.len() > 300,
		"the whole registry is read (got {})",
		Events.len()
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "CommandsExecute" && Each.Wire == "commands:execute"
		}),
		"the command channel is read"
	);

	let (Aliases, Predicates, Tiers, _) =
		ChannelExtract::RouteTable::Fn(&Text, "Channel.rs")
			.expect("the route metadata is extracted");

	assert!(
		Aliases.iter().any(|Each| {
			Each.Channel == "localFilesystem" && Each.Prefix == "file"
		}),
		"the filesystem alias is read"
	);

	assert!(
		Predicates.iter().any(|Each| Each.Prefix == "extensionHostStarter"),
		"the extension-host predicate is read"
	);

	assert!(
		Tiers.iter().any(|Each| {
			Each.Prefix == "file" && Each.Capability == "FileSystem"
		}),
		"the file tier capability is read"
	);
}

/// The pinned Sky bridge yields its SkyEvent listeners through the event table.
#[test]
fn SkyChannel_TypeScript_Pinned_InstallDebug() {
	let Text = Land("Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts");

	let Events = LibraryMaintain::Codegen::Sync::SkyEvent::Spelled(&LandRoot())
		.expect("the event table reads");

	let Found =
		SkyChannelExtract::TypeScript(&Text, "InstallDebug.ts", &Events)
			.expect("the Sky module parses");

	assert!(
		Found.iter().any(|Each| Each.Name == "sky://debug/consoleAppend"),
		"the DebugConsoleAppend listener is read (got {} rows)",
		Found.len()
	);
}

/// VS Code's own command test data feeds the extractor: the ids its
/// `commands.test.ts` registers are read from the pinned test module.
#[test]
#[ignore = "Derive::Command::Extract Limits: calls inside function bodies (VS Code test() callbacks) are not read"]
fn Command_Pinned_VSCodeTestData() {
	let Text = Pinned("vs/platform/commands/test/common/commands.test.ts");

	let Found = CommandExtract::Fn(&Text, "commands.test.ts")
		.expect("the pinned test module is extracted");

	let Ids:Vec<&str> = Found
		.Registration
		.iter()
		.filter(|Each| Each.Kind == "Command")
		.map(|Each| Each.Command.as_str())
		.collect();

	for Expected in ["foo", "test", "test2"] {
		assert!(
			Ids.contains(&Expected),
			"VS Code test-data command `{Expected}` is read (got {Ids:?})"
		);
	}
}

/// The provider rows derive from the channel swallow policy in `Route::Swallow`
/// and map to one swallow rule per active row.
#[test]
fn Provider_Pinned_Swallow_Policy() {
	let Rows = LibraryMaintain::Derive::Provider::Fn(&LandRoot())
		.expect("the provider rows derive from Route::Swallow");

	assert!(!Rows.is_empty(), "the swallow policy yields provider rows");

	assert!(
		Rows.iter().all(|Each| {
			Each.Plane == "RendererMain"
				&& Each.State == "Active"
				&& !Each.Channel.is_empty()
		}),
		"every derived provider is an active RendererMain channel row"
	);

	let mut IDs:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	IDs.sort();

	IDs.dedup();

	assert_eq!(IDs.len(), Rows.len(), "every derived provider has one id");

	for Each in &Rows {
		assert!(
			Store::Provider::Validate(std::path::Path::new(""), Each).is_ok(),
			"derived provider `{}` validates",
			Each.ID
		);
	}

	let Rules = Store::Provider::Swallow_Rules(&Rows);

	assert_eq!(Rules.len(), Rows.len(), "every active row yields one rule");

	let Find = |Pattern:&str| {
		Rules
			.iter()
			.find(|Each| Each.0 == Pattern)
			.map(|Each| (Each.1.clone(), Each.2.clone()))
	};

	assert_eq!(
		Find("statusbar:set"),
		Some((String::from("SWALLOW"), String::from("Wind")))
	);

	assert_eq!(
		Find("telemetry:*"),
		Some((String::from("DISCARD"), String::from("None")))
	);

	assert_eq!(
		Find("MountainIPCInvoke"),
		Some((String::from("SWALLOW"), String::from("Mountain")))
	);

	assert_eq!(
		Find("scm:"),
		Some((String::from("SWALLOW"), String::from("Cocoon")))
	);
}

/// A synthetic channel module shows the provider derivation: every
/// `Route::Swallow` row becomes one active RendererMain provider whose digest
/// validates, and each maps to the swallow rule the Wind shim consumes.
#[test]
fn Provider_Synthetic_Swallow_Rows() {
	let Root = std::env::temp_dir().join(format!(
		"maintain-provider-swallow-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	let At = Root.join("Element/Common/Configuration/Source/IPC/Channel.rs");

	std::fs::create_dir_all(At.parent().expect("parent"))
		.expect("scratch directory");

	std::fs::write(
		&At,
		concat!(
			"pub mod Route {\n",
			"	pub const Alias:&[(&str, &str)] = &[(\"localFilesystem\", \
			 \"file\")];\n",
			"	pub const Predicate:&[&str] = &[\"extensionHostStarter\"];\n",
			"	pub const Tier:&[(&str, &str)] = &[(\"file\", \"FileSystem\")];\n",
			"	pub const Swallow:&[(&str, &str, &str)] = &[\n",
			"		(\"statusbar:set\", \"Native\", \"Wind\"),\n",
			"		(\"telemetry:*\", \"Discard\", \"None\"),\n",
			"	];\n",
			"}\n",
		),
	)
	.expect("writes the fixture channel module");

	let Rows = LibraryMaintain::Derive::Provider::Fn(&Root)
		.expect("the provider rows derive");

	assert_eq!(Rows.len(), 2, "every swallow row becomes one provider row");

	for Each in &Rows {
		assert!(
			Store::Provider::Validate(std::path::Path::new(""), Each).is_ok(),
			"derived provider `{}` validates",
			Each.ID
		);
	}

	let Rules = Store::Provider::Swallow_Rules(&Rows);

	assert_eq!(Rules.len(), Rows.len(), "every active row yields one rule");

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.0 == "statusbar:set")
			.map(|Each| (Each.1.as_str(), Each.2.as_str())),
		Some(("SWALLOW", "Wind")),
		"a native row swallows to its owner"
	);

	assert_eq!(
		Rules
			.iter()
			.find(|Each| Each.0 == "telemetry:*")
			.map(|Each| (Each.1.as_str(), Each.2.as_str())),
		Some(("DISCARD", "None")),
		"a discard row drops the channel"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
