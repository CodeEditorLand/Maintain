//! # LibraryMaintain::Test::Knowledge::Channel: the wire name the emitter and the listener share
//!
//! ## Contract
//!
//! - `Extract::Fn(<Text>, "SkyEvent.rs", "DefineSkyEvents")`: returns more than
//!   20 events, including `InputBoxShow` with wire `sky://input-box/show` and
//!   `UIShowMessageRequest`.
//! - `Extract::Call(<Source>, "UserInterfaceProvider.rs")`: finds
//!   `InputBoxShow` emitted in `ShowInputBox`.
//! - `Extract::Closure(<Events>, <Calls>)`: joins variant, wire name and
//!   enclosing function into one route.
//! - `Alias_Parity`: the channel and Sky event generators read Common's `const
//!   Aliases` through `Derive::Channel::Extract::Aliases` and apply the
//!   declared TypeScript spelling; the source tables keep 572 and 182 rows.
//! - `SkyChannels_Coverage`: every `DefineSkyEvents!` wire appears in
//!   `SkyChannels.ts` or the explicit `NoLiveEmitter` allowlist, every row has
//!   at least one `EmittedFrom` path, every `EmittedFrom` path exists,
//!   `ListenedFromSky` agrees with a fresh Sky listener scan, and the row and
//!   count pins stay 182.
//! - `Sky_Live_Caller_Provenance`: the four rows that previously named only
//!   legacy helpers name their live dispatcher or tile callers, and the dead
//!   task channels are absent; the webview find-in-frame rows name their
//!   `IPC/WindServiceHandlers/Webview.rs` emitter and none of the dynamic
//!   webview lifecycle files, and the dead terminal closed/opened channels are
//!   absent.
//! - `Handler_Unresolved_Refused`: `Derive::Handler::Extract::Join` refuses an
//!   ARRT module with neither a vocabulary/channel match nor an override row;
//!   `Handler_Registry_Resolves` keeps the registry's 287 rows resolving.
//!
//! ## Limits
//!
//! - Reads the pinned Common and Mountain sources; it does not prove every
//!   event is covered.
//! - Asserts one exact variant/wire pair and one call pair, not the full table.
//! - Does not assert the Sky bridge relay: the SkyBridge relay table is no
//!   longer a CI/test gate (the source stays).
//! - `Alias_Parity` pins the Common alias pairs by their declared spellings; it
//!   does not compare the checked-in Wind mirror bytes.
//! - `SkyChannels_Coverage` scans with the same `Derive::SkyChannel::Extract`
//!   visitor the generator uses; it is independent of the generator module, not
//!   of the syntax reader.
//!
//! Because: neither side writes the wire literal, so the join is derived from
//! the shared event table.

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

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{
	Codegen::Sync::{
		Channel as ChannelMirror,
		Relative,
		SkyEvent as SkyEventMirror,
		Walk,
	},
	Derive::{
		Channel::Extract,
		Handler::Extract as HandlerExtract,
		SkyChannel::Extract as SkyChannelExtract,
	},
};

/// SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.
///
/// Empty today: all 182 wires are represented. Add a wire here only with the
/// reason it has no live emitter.
const NoLiveEmitter:&[&str] = &[];

/// Assert the event table yields the input-box wire name, call site and joined
/// route.
#[test]
fn Table() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Common/Configuration/Source/IPC/SkyEvent.rs");

	let Text =
		std::fs::read_to_string(&Root).expect("the event table is readable");

	let Events = Extract::Fn(&Text, "SkyEvent.rs", "DefineSkyEvents")
		.expect("the table is extracted");

	assert!(
		Events.len() > 20,
		"the table carries the whole event set, not a fragment"
	);

	assert!(
		Events.iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
		}),
		"the input-box channel is derived from its variant"
	);

	assert!(
		Events.iter().any(|Each| Each.Variant == "UIShowMessageRequest"),
		"the request variants are in the same table"
	);

	let Provider = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/Environment/UserInterfaceProvider.rs",
	);

	let Source =
		std::fs::read_to_string(&Provider).expect("the provider is readable");

	let Calls = Extract::Call(&Source, "UserInterfaceProvider.rs")
		.expect("the call sites are extracted");

	assert!(
		Calls.iter().any(|Each| {
			Each.Variant == "InputBoxShow" && Each.Function == "ShowInputBox"
		}),
		"the emitter names the variant, and the enclosing function is the \
		 owner"
	);

	assert!(
		Extract::Closure(&Events, &Calls).iter().any(|Each| {
			Each.Variant == "InputBoxShow"
				&& Each.Wire == "sky://input-box/show"
				&& Each.Function == "ShowInputBox"
		}),
		"the emitter, the variant and the wire name join into one route"
	);
}

/// The generators read the Common alias consts and apply the declared
/// TypeScript spelling to both mirrors.
#[test]
fn Alias_Parity() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let CommonChannel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/IPC/Channel.rs"),
	)
	.expect("the channel source is readable");

	let ChannelAliases = Extract::Aliases(&CommonChannel, "Channel.rs")
		.expect("the channel aliases are extracted");

	assert!(
		ChannelAliases.contains(&(
			"LanguagesGetEncodedLanguageID".to_string(),
			"LanguagesGetEncodedLanguageId".to_string(),
		)),
		"the channel alias ledger is the one Common declares"
	);

	let ChannelRows =
		Extract::Fn(&CommonChannel, "Channel.rs", "DefineChannels")
			.expect("the channel table is extracted");

	assert_eq!(ChannelRows.len(), 572, "the channel table pin changed");

	let Channel = ChannelMirror::Fn(&Land).expect("the channel mirror renders");

	for (RustName, TypeScript) in &ChannelAliases {
		assert!(
			Channel.Text.contains(&format!("\t{TypeScript}: ")),
			"the channel mirror omits the declared TypeScript alias \
			 {TypeScript}"
		);

		assert!(
			!Channel.Text.contains(&format!("\t{RustName}: ")),
			"the channel mirror kept the Rust spelling {RustName} instead of \
			 its declared alias"
		);
	}

	let CommonSkyEvent = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/IPC/SkyEvent.rs"),
	)
	.expect("the Sky event source is readable");

	let SkyEventAliases = Extract::Aliases(&CommonSkyEvent, "SkyEvent.rs")
		.expect("the Sky event aliases are extracted");

	assert!(
		SkyEventAliases.contains(&(
			"TerminalProcessID".to_string(),
			"TerminalProcessId".to_string(),
		)),
		"the Sky event alias ledger is the one Common declares"
	);

	let SkyEventRows =
		Extract::Fn(&CommonSkyEvent, "SkyEvent.rs", "DefineSkyEvents")
			.expect("the Sky event table is extracted");

	assert_eq!(SkyEventRows.len(), 182, "the Sky event table pin changed");

	let SkyEvent =
		SkyEventMirror::Fn(&Land).expect("the Sky event mirror renders");

	for (RustName, TypeScript) in &SkyEventAliases {
		assert!(
			SkyEvent.Text.contains(&format!("\t{TypeScript}: ")),
			"the Sky event mirror omits the declared TypeScript alias \
			 {TypeScript}"
		);

		assert!(
			!SkyEvent.Text.contains(&format!("\t{RustName}: ")),
			"the Sky event mirror kept the Rust spelling {RustName} instead of \
			 its declared alias"
		);
	}
}

/// One generated `SkyChannels.ts` row.
struct SkyChannelRow {
	/// The `sky://` channel wire.
	Name:String,

	/// The Mountain or Vine files the channel is emitted from.
	EmittedFrom:Vec<String>,

	/// Whether Sky listens for the channel.
	ListenedFromSky:bool,
}

/// Parse the generated `SkyChannels` JSON array literal.
fn SkyChannelRows(Text:&str) -> Vec<SkyChannelRow> {
	let Start =
		Text.find("export const SkyChannels").expect("the rows declaration");

	let Open =
		Text[Start..].find("= [").expect("the rows array opener") + Start + 2;

	let End = Text.rfind("] as const;").expect("the rows array terminator");

	let Value:serde_json::Value = serde_json::from_str(&Text[Open..=End])
		.expect("the generated rows are JSON");

	Value
		.as_array()
		.expect("the generated rows are an array")
		.iter()
		.map(|Each| {
			SkyChannelRow {
				Name:Each["Name"].as_str().expect("the row Name").to_string(),

				EmittedFrom:Each["EmittedFrom"]
					.as_array()
					.expect("the row EmittedFrom")
					.iter()
					.map(|Path| {
						Path.as_str().expect("the emitter path").to_string()
					})
					.collect(),

				ListenedFromSky:Each["ListenedFromSky"]
					.as_bool()
					.expect("the row ListenedFromSky"),
			}
		})
		.collect()
}

/// The generated SkyChannels rows cover every SkyEvent wire, name existing
/// emitter files, and agree with a fresh Sky listener scan.
#[test]
fn SkyChannels_Coverage() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Common = Root.join("../Common/Configuration/Source/IPC/SkyEvent.rs");

	let Source = std::fs::read_to_string(&Common)
		.expect("the Sky event source is readable");

	let Events = Extract::Fn(&Source, "SkyEvent.rs", "DefineSkyEvents")
		.expect("the Sky event table is extracted");

	assert_eq!(Events.len(), 182, "the Sky event table pin changed");

	let Mirror =
		Land.join("Element/Sky/Source/Function/Generated/SkyChannels.ts");

	let Text =
		std::fs::read_to_string(&Mirror).expect("SkyChannels.ts is readable");

	let Rows = SkyChannelRows(&Text);

	assert_eq!(Rows.len(), 182, "the SkyChannels row pin changed");

	assert!(
		Text.contains("export const SkyChannelCount = 182;"),
		"the SkyChannels count pin changed"
	);

	let Names:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Name.as_str()).collect();

	let Empty:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty())
		.map(|Each| Each.Name.as_str())
		.collect();

	assert!(
		Empty.is_empty(),
		"{} SkyChannels rows have no emitter: {Empty:?}",
		Empty.len()
	);

	let Missing:Vec<&str> = Events
		.iter()
		.map(|Each| Each.Wire.as_str())
		.filter(|Wire| !Names.contains(Wire) && !NoLiveEmitter.contains(Wire))
		.collect();

	assert!(
		Missing.is_empty(),
		"{} SkyEvent wires are absent from SkyChannels.ts and not allowlisted: \
		 {Missing:?}",
		Missing.len()
	);

	let mut MissingPaths:Vec<(String, String)> = Vec::new();

	for Row in &Rows {
		for Path in &Row.EmittedFrom {
			if !Land.join(Path).is_file() {
				MissingPaths.push((Row.Name.clone(), Path.clone()));
			}
		}
	}

	assert!(
		MissingPaths.is_empty(),
		"{} EmittedFrom paths do not exist: {MissingPaths:?}",
		MissingPaths.len()
	);

	let Spelled = SkyEventMirror::Spelled(&Land)
		.expect("the spelled event table resolves");

	let Paths = Walk::Fn(&Land.join("Element/Sky/Source"));

	let mut Listened:BTreeSet<String> = BTreeSet::new();

	for At in Paths {
		match At.extension().and_then(|Each| Each.to_str()) {
			Some("ts") | Some("tsx") => {},

			_ => continue,
		}

		let Text =
			std::fs::read_to_string(&At).expect("the Sky source is readable");

		let Relative = Relative::Fn(&Land, &At);

		for Each in SkyChannelExtract::TypeScript(&Text, &Relative, &Spelled)
			.expect("the Sky listener scan parses")
		{
			Listened.insert(Each.Name);
		}
	}

	let mut Mismatched:Vec<(String, bool, bool)> = Vec::new();

	for Row in &Rows {
		let Scanned = Listened.contains(&Row.Name);

		if Row.ListenedFromSky != Scanned {
			Mismatched.push((Row.Name.clone(), Row.ListenedFromSky, Scanned));
		}
	}

	assert!(
		Mismatched.is_empty(),
		"{} ListenedFromSky rows disagree with the Sky listener scan: \
		 {Mismatched:?}",
		Mismatched.len()
	);

	let ListenerOnly:Vec<&String> =
		Listened.iter().filter(|Wire| !Names.contains(Wire.as_str())).collect();

	assert!(
		ListenerOnly.is_empty(),
		"{} scanned Sky listener wires have no SkyChannels row: {ListenerOnly:?}",
		ListenerOnly.len()
	);
}

/// The previously legacy-only rows name live callers; the dead task channels
/// are absent from the catalog.
#[test]
fn Sky_Live_Caller_Provenance() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Mirror =
		Land.join("Element/Sky/Source/Function/Generated/SkyChannels.ts");

	let Text =
		std::fs::read_to_string(&Mirror).expect("SkyChannels.ts is readable");

	let Rows = SkyChannelRows(&Text);

	let Expected:[(&str, &str); 4] = [
		(
			"sky://decorations/changed",
			"RPC/CocoonService/GenericRequest/Dispatcher.rs",
		),
		("sky://editor/saveAll", "VSCodeAPI/workspace/saveAll.rs"),
		(
			"sky://output/hide",
			"RPC/CocoonService/GenericNotification/Dispatcher.rs",
		),
		(
			"sky://progress/update",
			"Track/Effect/CreateEffectForRequest/MainThread.rs",
		),
	];

	for (Wire, Caller) in Expected {
		let Row = Rows
			.iter()
			.find(|Each| Each.Name.as_str() == Wire)
			.unwrap_or_else(|| panic!("missing catalog row {Wire}"));

		assert!(
			Row.EmittedFrom.iter().any(|Path| Path.ends_with(Caller)),
			"{Wire} provenance omits live caller {Caller}: {:?}",
			Row.EmittedFrom
		);
	}

	for Wire in ["sky://webview/findInFrame", "sky://webview/stopFindInFrame"] {
		let Row = Rows
			.iter()
			.find(|Each| Each.Name.as_str() == Wire)
			.unwrap_or_else(|| panic!("missing catalog row {Wire}"));

		assert!(
			Row.EmittedFrom.iter().any(|Path| {
				Path.ends_with("IPC/WindServiceHandlers/Webview.rs")
			}),
			"{Wire} provenance omits the live Webview.rs emitter: {:?}",
			Row.EmittedFrom
		);

		for NonEmitter in [
			"SkyEmit/WebviewLifecycle.rs",
			"Track/Effect/CreateEffectForRequest/Webview.rs",
			"Server/Notification/WebviewLifecycle.rs",
			"GenericNotification/Dispatcher.rs",
			"MountainVinegRPCService.rs",
		] {
			assert!(
				!Row.EmittedFrom.iter().any(|Path| Path.ends_with(NonEmitter)),
				"{Wire} provenance still names non-emitter {NonEmitter}: {:?}",
				Row.EmittedFrom
			);
		}
	}

	for Dead in [
		"sky://task/execute",
		"sky://task/terminate",
		"sky://terminal/closed",
		"sky://terminal/opened",
	] {
		assert!(
			!Rows.iter().any(|Each| Each.Name.as_str() == Dead),
			"dead channel {Dead} is still in the catalog"
		);
	}
}

/// An ARRT module with neither a vocabulary/channel match nor an override row
/// is refused; an override row resolves the module explicitly.
#[test]
fn Handler_Unresolved_Refused() {
	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Empty = HandlerExtract::Wires("", "");

	let Refused = HandlerExtract::Join(
		"pub async fn Fn() {}\n",
		&format!("{Base}/NoSuchModule.rs"),
		&Empty,
	);

	assert!(
		Refused.is_err(),
		"an ARRT module with neither a vocabulary/channel match nor an override \
		 row must fail generation"
	);

	let Pinned = HandlerExtract::Join(
		"pub async fn Fn() {}\n",
		&format!("{Base}/Utilities/LocalhostURL/Get.rs"),
		&Empty,
	)
	.expect("an explicit override row resolves the module");

	assert_eq!(Pinned.len(), 1);

	assert_eq!(Pinned[0].WireName, "utilities:localhostURL:get");
}

/// The handler registry keeps its 287-row pin and every ARRT row resolves to
/// the wire the registry records.
#[test]
fn Handler_Registry_Resolves() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Vocabulary = std::fs::read_to_string(
		Root.join("../../Substrate/Store/Source/Vocabulary.rs"),
	)
	.expect("the IPC vocabulary is readable");

	let Channel = std::fs::read_to_string(
		Root.join("../Common/Configuration/Source/IPC/Channel.rs"),
	)
	.expect("the channel table is readable");

	let Wires = HandlerExtract::Wires(&Vocabulary, &Channel);

	let Text = std::fs::read_to_string(Root.join(
		"../Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json",
	))
	.expect("the handler registry is readable");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the handler registry is JSON");

	assert_eq!(
		Value["Total"].as_u64(),
		Some(287),
		"the handler registry Total pin changed"
	);

	let Rows = Value["Handlers"].as_array().expect("the handler registry rows");

	assert_eq!(Rows.len(), 287, "the handler registry row pin changed");

	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let mut Unresolved:Vec<String> = Vec::new();

	for Row in Rows {
		let Module = Row["Module"].as_str().unwrap_or("");

		if Module.is_empty() {
			continue;
		}

		let Path = format!("{Base}/{}.rs", Module.replace("::", "/"));

		match HandlerExtract::Join("pub async fn Fn() {}\n", &Path, &Wires) {
			Ok(Found)
				if Found.first().map(|Each| Each.WireName.as_str())
					== Row["WireName"].as_str() => {},

			Ok(Found) => {
				Unresolved.push(format!(
					"{Module}: got {:?}, expected {:?}",
					Found.first().map(|Each| Each.WireName.as_str()),
					Row["WireName"].as_str()
				))
			},

			Err(Errors) => {
				Unresolved.push(format!("{Module}: {}", Errors.join("; ")))
			},
		}
	}

	assert!(
		Unresolved.is_empty(),
		"{} handler registry rows do not resolve to their wire: {Unresolved:?}",
		Unresolved.len()
	);
}
