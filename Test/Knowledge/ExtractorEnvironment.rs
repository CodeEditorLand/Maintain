//! # Maintain::Test::Knowledge::ExtractorEnvironment: the Derive extractors read pinned source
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

use Maintain::Derive::{
	Channel::Extract as ChannelExtract,
	Command::Extract as CommandExtract,
	Diff::Extract as DiffExtract,
	Handler::Extract as HandlerExtract,
	Registration::Extract as RegistrationExtract,
	Runtime::{Extract as RuntimeExtract, Resolve},
	Track::{Extract as TrackExtract, Project::Predicate},
};

/// The crate root (`Element/Maintain`).
fn Root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// The Land root (`../..` from the crate root).
fn LandRoot() -> PathBuf {
	Root().parent().and_then(|Each| Each.parent()).expect("land root")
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
	let Text = Pinned("vs/workbench/browser/actions/windowActions.ts");

	let Found = CommandExtract::Fn(&Text, "windowActions.ts")
		.expect("the module is extracted");

	assert!(
		Found.Registration.iter().any(|Each| {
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

	assert_eq!(ServerReceipt.Candidate, ServerReceipt.Recognized);
	assert_eq!(ServerReceipt.Unsupported, 0);

	// Documented limit: registrations are read from top-level expression
	// statements and function bodies, not from nested `if` blocks. The two
	// telemetry bindings at lines 214 and 216 are omitted from both Records
	// and Candidate, so the receipt undercounts the source's call sites.
	let Calls = Server.matches("services.set(").count();

	assert_eq!(
		ServerReceipt.Candidate as usize,
		Bindings.len(),
		"the receipt agrees with the records it produced"
	);

	assert!(
		ServerReceipt.Candidate as usize < Calls,
		"the two services.set calls inside the telemetry if/else are not counted"
	);

	assert!(
		!Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"the telemetry bindings inside the if/else block are omitted"
	);
}

/// Derive::Registration::Extract Limits: it walks top-level expression
/// statements and function bodies but not `if`/`else` blocks.
/// `serverServices.ts` sets `IServerTelemetryService` inside
/// `if (supportsTelemetry(...))` at lines 214 and 216; both are omitted from
/// `Records` and `Candidate`, so the receipt reports zero unsupported.
#[test]
#[ignore = "Derive::Registration::Extract Limits: if/else bindings are not walked"]
fn Registration_Telemetry_Bindings_Inside_If() {
	let Server = Pinned("vs/server/node/serverServices.ts");

	let Bindings = RegistrationExtract::Fn(&Server, "serverServices.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"both IServerTelemetryService bindings are inside if/else and omitted"
	);

	let Receipt = RegistrationExtract::Receipt(&Server, "serverServices.ts")
		.expect("the pass is counted");

	assert_eq!(
		Receipt.Candidate as usize,
		Server.matches("services.set(").count(),
		"every services.set call site is a candidate"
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

	assert_eq!(Domains.len(), 27, "the dispatcher tries 27 domains");

	assert_eq!(Domains[0].Name, "Shim");

	assert_eq!(Domains[1].Name, "FileSystem");

	assert_eq!(Domains[15].Name, "UserInterface");

	assert_eq!(Domains[16].Name, "WindowUI");

	let Keybinding = Domains
		.iter()
		.find(|Each| Each.Name == "Keybinding")
		.expect("Keybinding is a domain");

	assert!(Keybinding.Predicate.contains(&Predicate::Enum::Exact(
		"Keybinding.GetResolved".to_string()
	)));

	assert!(
		Keybinding.Operation.contains(&"Keybinding.GetResolved".to_string())
	);

	let FileWatcher = Domains
		.iter()
		.find(|Each| Each.Name == "FileWatcher")
		.expect("FileWatcher is a domain");

	assert_eq!(FileWatcher.Operation.len(), 2, "two arms are implemented");

	assert_eq!(
		TrackExtract::Compare(&Domains)
			.iter()
			.find(|Each| Each.Domain == "FileWatcher")
			.expect("FileWatcher has a selection")
			.Unimplemented
			.len(),
		3,
		"Watch, Unwatch and WatchStatus are claimed but unimplemented"
	);

	// Documented limit: a `Matches` body with no `match` is classified from
	// its last expression. Git states `MethodName == "$gitExec"` and Grove
	// states `MethodName.starts_with("grove:")`.
	let Git = Domains
		.iter()
		.find(|Each| Each.Name == "Git")
		.expect("Git is a domain");

	assert!(
		Git.Predicate.contains(&Predicate::Enum::Exact("$gitExec".to_string())),
		"a non-match equality predicate is classified from its last expression"
	);

	let Grove = Domains
		.iter()
		.find(|Each| Each.Name == "Grove")
		.expect("Grove is a domain");

	assert!(
		Grove
			.Predicate
			.contains(&Predicate::Enum::Prefix("grove:".to_string())),
		"a non-match starts_with predicate is classified from its last expression"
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

	assert_eq!(
		Entries.len(),
		Text.matches("/NODE/").count(),
		"every cache key is read; no documented skipped key exists in the pinned cache"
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

	let Vocabulary = Land("Substrate/Store/Source/Vocabulary.rs");

	let Channel = Land("Element/Common/Configuration/Source/IPC/Channel.rs");

	let Wires = HandlerExtract::Wires(&Vocabulary, &Channel);

	let Joined = HandlerExtract::Join(&Text, Relative, &Wires)
		.expect("the pinned handler parses with wires");

	assert!(
		Joined.iter().any(|Each| {
			Each.Module == "Model::TextfileRead"
				&& Each.FunctionName == "Fn"
				&& Each.WireName == "textFile:read"
		}),
		"the vocabulary wire replaces the path-derived wire"
	);

	// Documented limit: an ARRT export is recognised only under
	// `WindServiceHandlers/`.
	let Outside = "Element/Mountain/Configuration/Source/Model/TextfileRead.rs";

	let OutsideRows =
		HandlerExtract::Fn(&Text, Outside).expect("the source parses");

	assert!(
		OutsideRows.is_empty(),
		"the same source outside the handler tree yields no ARRT row"
	);
}

/// The pinned document provider yields its call sites and their joined wires;
/// the tuple-returning helper and the test module are recorded as blind spots.
#[test]
fn Channel_Pinned_OpenDocument_Calls() {
	let Relative = "Element/Mountain/Configuration/Source/Environment/DocumentProvider/OpenDocument.rs";

	let Text = Land(Relative);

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

	let Events = Maintain::Codegen::Sync::SkyEvent::Raw(&LandRoot())
		.expect("the event table reads");

	let Routes = ChannelExtract::Closure(&Events, &Calls);

	assert!(
		Routes.iter().any(|Each| {
			Each.Function == "OpenDocument"
				&& Each.Variant == "DocumentsOpen"
				&& Each.Wire == "sky://documents/open"
		}),
		"the variant joins to the wire the event table states"
	);
}

/// Derive::Channel::Extract::Call Limits: it descends only into `Item::Fn` and
/// `Item::Impl` methods and does not walk tuple expressions. `OpenDocument.rs`
/// emits `WindowShowTextDocument` from the tuple-returning `AlreadyOpenEvent`
/// (line 51) and from the `#[cfg(test)] mod Test` (lines 235 and 241); those
/// three calls are omitted while the `OpenDocument` call is found.
#[test]
#[ignore = "Derive::Channel::Extract Limits: tuple expressions and nested modules are not walked"]
fn Channel_Tuple_And_Test_Module_Calls_Are_Not_Read() {
	let Relative = "Element/Mountain/Configuration/Source/Environment/DocumentProvider/OpenDocument.rs";

	let Text = Land(Relative);

	let Calls = ChannelExtract::Call(&Text, "OpenDocument.rs")
		.expect("the pinned file parses");

	assert!(
		Calls.iter().any(|Each| {
			Each.Function == "AlreadyOpenEvent"
				&& Each.Variant == "WindowShowTextDocument"
		}),
		"the tuple-returning helper's call would be read"
	);

	assert_eq!(
		Text.matches("SkyEvent::Enum::").count(),
		Calls.len(),
		"every SkyEvent::Enum call in the file would be read"
	);
}
