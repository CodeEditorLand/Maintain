//! # LibraryMaintain::Test::Codegen::TransportManifest: transport manifest coverage and parity
//!
//! ## Contract
//!
//! - `Manifest_Rows_Validate`: `Derive::Transport::Fn` derives 2121 entries and
//!   266 channels, every row validates through
//!   `Common::Transport::Manifest::Validate::Manifest`, the catalog builds, and
//!   no entry id, channel id or classification triple repeats.
//! - `Common_Ipc_Channels_Covered`: every one of the 572
//!   `Common::IPC::Channel::Enum::All()` wires has an `IPC/<wire>` entry with
//!   the channel's priority and an `IPC/<prefix>` channel declaring its method.
//! - `Sky_Events_Covered`: every one of the 182
//!   `Common::IPC::SkyEvent::Enum::All()` wires has a `SkyEvent/<wire>` Event
//!   entry naming its variant.
//! - `Reverse_Routes_Covered`: every one of the 688 generated reverse rows (347
//!   notifications, 341 requests, 684 keys) has a `Reverse/<key>/<kind>` entry
//!   and is a method/event of the `Reverse` duplex channel.
//! - `Handlers_Covered`: every one of the 287 HandlerRegistry rows is the
//!   `Handler.Wire` of some manifest entry.
//! - `Effect_Claims_Covered`: every one of the 659 EffectClaims rows either
//!   resolves against the manifest name index or is a classified `EffectClaim`
//!   row (49 classified); no claim is both.
//! - `ChannelServer_Covered`: every one of the 76 ChannelServer `CHANNELS`
//!   pairs either aliases an `IPC/<prefix>` channel (71) or is a classified
//!   `ChannelServer` row (5).
//! - `Water_Vine_MainContext_Covered`: the 172 Water RPC handlers (167
//!   channels, 5 classified empty shapes), 1037 methods, 565 dispatch entries
//!   and 3 gaps are covered; Vine's `RPC.rs` handler shapes and `Water.proto`
//!   rpc names equal the Water shape set; all 176 Water route rows are
//!   classified; all 89 MainContext shapes and 565 method rows are a
//!   channel/gap and a dispatch row.
//! - `Rest_Facts_Classified`: the 99 Rest channel rows (60 ChannelServer
//!   aliases, 39 classified), 170 proxy rows (62 reverse-referenced, 108
//!   classified), 136 surface rows and 196 command rows are each covered or
//!   classified exactly once.
//! - `Generated_Files_Carry_Manifest`: the committed Rust and TypeScript
//!   manifests carry the producer banner, the pinned counts, parse as Rust and
//!   declare the exported tables.
//! - `Codegen_DryRun_Unchanged`: `Codegen::Transport::Fn(root, true)` reports
//!   no change and leaves both files byte-identical; the generator is wired
//!   into `Codegen::All::Operations` and `Codegen::Run::Fn`.
//! - `MUST` fail on any uncovered, duplicate or stale row (mechanism: equality
//!   assertions and `expect`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not write or regenerate any file.
//! - Static source/fact inspection only; the generated TypeScript is checked by
//!   the generator's own parser gate, not compiled here.
//!
//! Because: the manifest is one projection of the tables that own the
//! transport facts, so coverage is a join of the source tables against the
//! derived rows and the committed outputs.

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
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IpcChannel, SkyEvent as IpcSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use LibraryMaintain::{
	Build::Fact,
	Codegen::{All, Run, Transport as TransportCodegen, Verb},
	Derive::{
		Relay,
		Transport,
		Transport::{Extract, Policy, Project},
	},
};

/// The repository root (the Maintain package is `Element/Maintain`).
fn Root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Read one file, failing loudly when it is absent.
fn Read(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

/// The derived model, once per test.
fn Model() -> Project::Model {
	static MODEL:OnceLock<Project::Model> = OnceLock::new();

	MODEL
		.get_or_init(|| {
			Transport::Fn(&Root()).expect("transport manifest derives")
		})
		.clone()
}

/// The 688 reverse rows.
fn Reverse() -> Vec<Extract::Reverse> {
	Extract::Reverse(&Root()).expect("reverse rows")
}

/// The 287 HandlerRegistry rows.
fn Handlers() -> Vec<Extract::Handler> {
	Extract::Handlers(&Root()).expect("handler rows")
}

/// The 76 ChannelServer pairs.
fn ChannelServer() -> Vec<(String, String)> {
	Extract::ChannelServer(&Root()).expect("channel server pairs")
}

/// The 172/1037/565/3 Water RPC tables.
fn Water() -> Extract::WaterRpc {
	Extract::WaterRpc(&Root()).expect("water rpc tables")
}

/// Every generated manifest row validates and every id is unique.
#[test]
fn Manifest_Rows_Validate() {
	let Model = Model();

	Validate::Manifest(&Model.Entries, &Model.Channels)
		.expect("derived manifest validates");

	assert_eq!(Model.Entries.len(), 2121, "manifest entries");

	assert_eq!(Model.Channels.len(), 266, "manifest channels");

	assert_eq!(Model.Classified.len(), 717, "classified source rows");

	let Catalog =
		Lookup::Catalog::New(Model.Entries.clone(), Model.Channels.clone())
			.expect("catalog builds");

	assert_eq!(Catalog.Entries.len(), 2121, "catalog entries");

	assert_eq!(Catalog.Channels.len(), 266, "catalog channels");

	assert!(Catalog.Channel("Reverse").is_some(), "reverse channel");

	let Kinds:BTreeMap<&str, usize> =
		Model.Entries.iter().fold(BTreeMap::new(), |mut Map, Each| {
			*Map.entry(match Each.Kind {
				Kind::Request => "Request",

				Kind::Notification => "Notification",

				Kind::Event => "Event",

				Kind::ChannelCall => "ChannelCall",

				Kind::ChannelEvent => "ChannelEvent",
			})
			.or_default() += 1;

			Map
		});

	assert_eq!(Kinds.get("ChannelCall"), Some(&1478), "ChannelCall entries");

	assert_eq!(Kinds.get("ChannelEvent"), Some(&347), "ChannelEvent entries");

	assert_eq!(Kinds.get("Event"), Some(&182), "Event entries");

	assert_eq!(Kinds.get("Request"), Some(&114), "Request entries");

	let Calls = Model
		.Channels
		.iter()
		.filter(|Each| Each.Kind == ChannelKind::Call)
		.count();

	assert_eq!(Calls, 265, "call channels");

	assert_eq!(
		Model
			.Channels
			.iter()
			.filter(|Each| Each.Kind == ChannelKind::Duplex)
			.count(),
		1,
		"duplex channel"
	);

	let mut IDs:BTreeSet<&str> = BTreeSet::new();

	for Each in &Model.Entries {
		assert!(IDs.insert(Each.ID.as_str()), "duplicate entry id {}", Each.ID);
	}

	let mut Channel_IDs:BTreeSet<&str> = BTreeSet::new();

	for Each in &Model.Channels {
		assert!(
			Channel_IDs.insert(Each.ID.AsStr()),
			"duplicate channel id {}",
			Each.ID
		);
	}

	let mut Classified:BTreeSet<String> = BTreeSet::new();

	for Each in &Model.Classified {
		assert!(
			Classified
				.insert(format!("{}|{}|{}", Each.Source, Each.ID, Each.Reason)),
			"duplicate classification {} {}",
			Each.Source,
			Each.ID
		);
	}
}

/// Every Common IPC channel wire is an entry and a channel method.
#[test]
fn Common_Ipc_Channels_Covered() {
	let Model = Model();

	let Wires = IpcChannel::Enum::All();

	assert_eq!(Wires.len(), Policy::ChannelCount, "IPC channel wires");

	for Variant in Wires {
		let Wire = Variant.AsStr();

		let (Prefix, Method) = match Wire.split_once(':') {
			Some((Head, Tail)) => (Head, Tail),

			None => (Wire, Wire),
		};

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == format!("IPC/{Wire}"))
			.unwrap_or_else(|| panic!("no IPC entry for {Wire}"));

		assert_eq!(Entry.Kind, Kind::ChannelCall, "{Wire} kind");

		assert_eq!(Entry.Priority, Variant.Priority(), "{Wire} priority");

		assert_eq!(
			Entry.ChannelId.as_ref().map(|Each| Each.AsStr().to_string()),
			Some(format!("IPC/{Prefix}")),
			"{Wire} channel id"
		);

		let Channel = Model
			.Channels
			.iter()
			.find(|Each| Each.ID.AsStr() == format!("IPC/{Prefix}"))
			.unwrap_or_else(|| panic!("no IPC channel for {Prefix}"));

		assert!(
			Channel.Methods.iter().any(|Each| Each == Method),
			"{Wire} method {Method} missing from IPC/{Prefix}"
		);
	}

	assert_eq!(Wires.len(), 572, "572 Common IPC wires covered");
}

/// Every Common Sky event wire is an Event entry.
#[test]
fn Sky_Events_Covered() {
	let Model = Model();

	let Events = IpcSkyEvent::Enum::All();

	assert_eq!(Events.len(), Policy::SkyEventCount, "Sky event wires");

	for Variant in Events {
		let Wire = Variant.AsStr();

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == format!("SkyEvent/{Wire}"))
			.unwrap_or_else(|| panic!("no SkyEvent entry for {Wire}"));

		assert_eq!(Entry.Kind, Kind::Event, "{Wire} kind");

		assert_eq!(Entry.Handler.Function, Variant.Name(), "{Wire} variant");
	}

	assert_eq!(Events.len(), 182, "182 Sky events covered");
}

/// Every reverse route row is an entry and a method/event of the reverse
/// channel.
#[test]
fn Reverse_Routes_Covered() {
	let Model = Model();

	let Rows = Reverse();

	assert_eq!(Rows.len(), Policy::ReverseRowCount, "reverse rows");

	let Notifications =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Requests = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let Keys:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(Notifications, 347, "reverse notifications");

	assert_eq!(Requests, 341, "reverse requests");

	assert_eq!(Keys.len(), 684, "reverse distinct keys");

	let Channel = Model
		.Channels
		.iter()
		.find(|Each| Each.ID.AsStr() == "Reverse")
		.expect("Reverse channel");

	assert_eq!(Channel.Kind, ChannelKind::Duplex, "reverse channel kind");

	assert_eq!(Channel.Methods.len(), 341, "reverse methods");

	assert_eq!(Channel.Events.len(), 347, "reverse events");

	for Row in &Rows {
		let ID = format!("Reverse/{}/{}", Row.Key, Row.Kind);

		let Entry = Model
			.Entries
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("no reverse entry for {ID}"));

		match Row.Kind.as_str() {
			"Request" => {
				assert_eq!(Entry.Kind, Kind::ChannelCall, "{ID} kind");

				assert!(
					Channel.Methods.contains(&Row.Key),
					"{ID} not a reverse method"
				);
			},

			"Notification" => {
				assert_eq!(Entry.Kind, Kind::ChannelEvent, "{ID} kind");

				assert!(
					Channel.Events.contains(&Row.Key),
					"{ID} not a reverse event"
				);
			},

			Other => panic!("{ID} has unknown kind {Other}"),
		}

		assert!(Entry.Proxy.is_some(), "{ID} proxy ref");

		assert_eq!(Entry.Shape.Source, ShapeSource::Rest, "{ID} shape source");

		assert!(!Entry.Shape.Name.is_empty(), "{ID} shape name");

		assert_eq!(
			Entry.ChannelId.as_ref().map(|Each| Each.AsStr()),
			Some("Reverse"),
			"{ID} channel id"
		);
	}
}

/// Every HandlerRegistry row is referenced by a manifest entry.
#[test]
fn Handlers_Covered() {
	let Model = Model();

	let Rows = Handlers();

	assert_eq!(Rows.len(), Policy::HandlerCount, "handler rows");

	let Referenced:BTreeSet<&str> =
		Model.Entries.iter().map(|Each| Each.Handler.Wire.as_str()).collect();

	for Row in &Rows {
		assert!(
			Referenced.contains(Row.WireName.as_str()),
			"handler {} is not referenced by any manifest entry",
			Row.WireName
		);
	}

	assert_eq!(Rows.len(), 287, "287 HandlerRegistry rows covered");
}

/// Every EffectClaims row resolves or is classified.
#[test]
fn Effect_Claims_Covered() {
	let Model = Model();

	let Path = "Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs";

	let Text = Read(&Root().join(Path));

	let Claims = Relay::Claims::Fn(&Text, Path).expect("effect claims");

	assert_eq!(Claims.len(), Policy::EffectClaimCount, "effect claims");

	let Names = Project::ClaimNames(&Model.Entries, &Model.Channels);

	let Classified:BTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Source == "EffectClaim")
		.map(|Each| Each.ID.as_str())
		.collect();

	let mut Matched = 0usize;

	let mut Unmatched = 0usize;

	for Claim in &Claims {
		let ID = format!("{}/{}/{}", Claim.Domain, Claim.Pattern, Claim.Kind);

		if Project::ClaimMatches(&Claim.Pattern, &Names) {
			assert!(
				!Classified.contains(ID.as_str()),
				"claim {ID} is both matched and classified"
			);

			Matched += 1;
		} else {
			assert!(
				Classified.contains(ID.as_str()),
				"claim {ID} is neither matched nor classified"
			);

			Unmatched += 1;
		}
	}

	assert_eq!(Matched + Unmatched, 659, "659 claims covered or classified");

	assert_eq!(Unmatched, 49, "49 unmatched claims classified");

	assert_eq!(Classified.len(), 49, "49 classified claim rows");
}

/// Every ChannelServer pair aliases an IPC channel or is classified.
#[test]
fn ChannelServer_Covered() {
	let Model = Model();

	let Pairs = ChannelServer();

	assert_eq!(Pairs.len(), Policy::ChannelServerCount, "ChannelServer rows");

	let Classified:BTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Source == "ChannelServer")
		.map(|Each| Each.ID.as_str())
		.collect();

	let mut Aliased = 0usize;

	let mut Missing = 0usize;

	for (Name, Prefix) in &Pairs {
		let Channel = Model
			.Channels
			.iter()
			.find(|Each| Each.ID.AsStr() == format!("IPC/{Prefix}"));

		match Channel {
			Some(_) => Aliased += 1,

			None => {
				assert!(
					Classified.contains(Name.as_str()),
					"ChannelServer {Name} -> {Prefix} is neither aliased nor classified"
				);

				Missing += 1;
			},
		}
	}

	assert_eq!(Aliased + Missing, 76, "76 ChannelServer pairs covered");

	assert_eq!(Aliased, 71, "71 ChannelServer aliases");

	assert_eq!(Missing, 5, "5 classified ChannelServer pairs");
}

/// Water RPC, route, Vine parity and MainContext rows are covered.
#[test]
fn Water_Vine_MainContext_Covered() {
	let Model = Model();

	let Water = Water();

	assert_eq!(Water.Handlers.len(), 172, "Water RPC handlers");

	assert_eq!(Water.Methods.len(), 1037, "Water RPC methods");

	assert_eq!(Water.Dispatch.len(), 565, "Water RPC dispatch rows");

	assert_eq!(Water.Gaps.len(), 3, "Water RPC gaps");

	let Channels:BTreeSet<&str> = Model
		.Channels
		.iter()
		.filter(|Each| Each.ID.AsStr().starts_with("ExtHostRPC/"))
		.map(|Each| Each.ID.AsStr())
		.collect();

	assert_eq!(Channels.len(), 167, "ExtHostRPC channels");

	for Handler in &Water.Handlers {
		let Methods = Water
			.Methods
			.iter()
			.filter(|Each| Each.Shape == Handler.Shape)
			.count();

		let ID = format!("ExtHostRPC/{}", Handler.Shape);

		if Methods == 0 {
			assert!(
				Model.Classified.iter().any(|Each| {
					Each.Source == "WaterRPC" && Each.ID == Handler.Surface
				}),
				"empty shape {} is not classified",
				Handler.Surface
			);
		} else {
			assert!(
				Channels.contains(ID.as_str()),
				"shape {} has no channel row",
				Handler.Shape
			);
		}
	}

	let Water_Shapes:BTreeSet<String> =
		Water.Handlers.iter().map(|Each| Each.Shape.clone()).collect();

	let Vine_Shapes:BTreeSet<String> = Extract::VineShapes(&Root())
		.expect("vine shapes")
		.into_iter()
		.collect();

	let Proto_Shapes:BTreeSet<String> = Extract::ProtoShapes(&Root())
		.expect("proto rpcs")
		.into_iter()
		.collect();

	assert_eq!(Vine_Shapes, Water_Shapes, "Vine RPC shapes equal Water RPC");

	assert_eq!(Proto_Shapes, Water_Shapes, "Water.proto rpcs equal Water RPC");

	let Routes = Extract::WaterRoute(&Root()).expect("water routes");

	assert_eq!(Routes.len(), 176, "Water route rows");

	let mut Kinds:BTreeMap<&str, usize> = BTreeMap::new();

	for Row in &Routes {
		*Kinds.entry(Row.Kind.as_str()).or_default() += 1;

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "WaterRoute" && Each.ID == Row.ID),
			"route {} is not classified",
			Row.ID
		);
	}

	assert_eq!(Kinds.get("Route"), Some(&4), "route rows");

	assert_eq!(Kinds.get("Combination"), Some(&120), "combination rows");

	assert_eq!(Kinds.get("Profile"), Some(&39), "profile rows");

	assert_eq!(Kinds.get("Overlay"), Some(&13), "overlay rows");

	let Main_Path = "Element/Cocoon/Configuration/Generated/MainContext.ts";

	let Main =
		Relay::MainContext::Fn(&Read(&Root().join(Main_Path)), Main_Path)
			.expect("main context");

	assert_eq!(Main.Shapes.len(), 89, "MainContext shapes");

	assert_eq!(Main.Methods, 565, "MainContext methods");

	let Dispatch:BTreeSet<(String, String)> = Water
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	for (Shape, Methods) in &Main.Shapes {
		let ID = format!("ExtHostRPC/{Shape}");

		if !Model.Channels.iter().any(|Each| Each.ID.AsStr() == ID) {
			assert!(
				Model
					.Classified
					.iter()
					.any(|Each| Each.Source == "MainContext" && Each.ID == ID),
				"MainContext shape {Shape} is neither a channel nor classified"
			);
		}

		for Method in Methods {
			assert!(
				Dispatch.contains(&(Shape.clone(), Method.clone())),
				"MainContext method {Shape}/{Method} has no dispatch row"
			);
		}
	}

	for Row in &Water.Dispatch {
		assert!(
			Model.Entries.iter().any(|Each| {
				Each.ID == format!("Water/Dispatch/{}", Row.Surface)
			}),
			"dispatch {} has no entry",
			Row.Surface
		);
	}
}

/// Rest fact rows are each covered or classified exactly once.
#[test]
fn Rest_Facts_Classified() {
	let Model = Model();

	let Knowledge = Root().join("Target/Knowledge.redb");

	let Channels = Fact::Read::<Store::Channel::Type>(
		&Knowledge,
		"channels",
		Store::Channel::Read,
	)
	.expect("channel facts");

	let Pairs = ChannelServer();

	let Vanilla:BTreeSet<&str> =
		Pairs.iter().map(|(Name, _)| Name.as_str()).collect();

	let mut Channel_Covered = 0usize;

	let mut Channel_Classified = 0usize;

	for Row in &Channels {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Source == "RestChannel" && Each.ID == ID);

		if Vanilla.contains(Row.ID.as_str()) {
			assert!(!Classified, "aliased channel {ID} is classified");

			Channel_Covered += 1;
		} else {
			assert!(Classified, "unaliased channel {ID} is not classified");

			Channel_Classified += 1;
		}
	}

	assert_eq!(Channels.len(), 99, "Rest channel rows");

	assert_eq!(Channel_Covered, 60, "Rest channel aliases");

	assert_eq!(Channel_Classified, 39, "classified Rest channels");

	let Proxies = Fact::Read::<Store::Proxy::Type>(
		&Knowledge,
		"proxies",
		Store::Proxy::Read,
	)
	.expect("proxy facts");

	let Reverse_Shapes:BTreeSet<&str> =
		Reverse().iter().map(|Each| Each.Shape.as_str()).collect();

	let mut Proxy_Covered = 0usize;

	let mut Proxy_Classified = 0usize;

	for Row in &Proxies {
		let ID = format!("{}@{}", Row.ID, Row.Module);

		let Classified = Model
			.Classified
			.iter()
			.any(|Each| Each.Source == "Proxy" && Each.ID == ID);

		if Reverse_Shapes.contains(Row.ID.as_str()) {
			assert!(!Classified, "referenced proxy {ID} is classified");

			Proxy_Covered += 1;
		} else {
			assert!(Classified, "unreferenced proxy {ID} is not classified");

			Proxy_Classified += 1;
		}
	}

	assert_eq!(Proxies.len(), 170, "Rest proxy rows");

	assert_eq!(Proxy_Covered, 62, "reverse-referenced proxies");

	assert_eq!(Proxy_Classified, 108, "classified proxies");

	let Surfaces = Fact::Read::<Store::Surface::Type>(
		&Knowledge,
		"surfaces",
		Store::Surface::Read,
	)
	.expect("surface facts");

	assert_eq!(Surfaces.len(), 136, "Rest surface rows");

	for Row in &Surfaces {
		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "Surface" && Each.ID == Row.ID),
			"surface {} is not classified",
			Row.ID
		);
	}

	let Commands = Fact::Read::<Store::Command::Type>(
		&Knowledge,
		"commands",
		Store::Command::Read,
	)
	.expect("command facts");

	assert_eq!(Commands.len(), 196, "Rest command rows");

	for Row in &Commands {
		let ID = format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0));

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "Command" && Each.ID == ID),
			"command {ID} is not classified"
		);
	}
}

/// The committed manifest files carry the producer banner and the counts.
#[test]
fn Generated_Files_Carry_Manifest() {
	let Root = Root();

	let Rust = Read(&Root.join(
		"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
	));

	let Ts =
		Read(&Root.join("Element/Wind/Source/Transport/Generated/Manifest.ts"));

	let Banner = "// Generated by Maintain Codegen Transport; do not edit.";

	assert!(Rust.contains(Banner), "Rust manifest carries the banner");

	assert!(Ts.starts_with(Banner), "TS manifest carries the banner");

	assert!(
		Rust.contains("pub const ENTRY_COUNT:usize = 2121usize;"),
		"Rust entry count"
	);

	assert!(
		Rust.contains("pub const CHANNEL_COUNT:usize = 266usize;"),
		"Rust channel count"
	);

	assert!(
		Rust.contains("pub const CLASSIFIED_COUNT:usize = 717usize;"),
		"Rust classified count"
	);

	assert!(Rust.contains("pub fn Entries()"), "Rust Entries");

	assert!(Rust.contains("pub fn Channels()"), "Rust Channels");

	assert!(Rust.contains("pub fn Catalog()"), "Rust Catalog");

	assert!(Ts.contains("export const ENTRY_COUNT = 2121;"), "TS entry count");

	assert!(
		Ts.contains("export const CHANNEL_COUNT = 266;"),
		"TS channel count"
	);

	assert!(
		Ts.contains("export const ENTRIES: readonly TransportEntryRow[]"),
		"TS Entries"
	);

	assert!(
		Ts.contains("export const CHANNELS: readonly TransportChannelRow[]"),
		"TS Channels"
	);

	assert!(
		Ts.contains(
			"export const CLASSIFIED: readonly TransportClassifiedRow[]"
		),
		"TS Classified"
	);

	syn::parse_file(&Rust).expect("generated Rust manifest parses");
}

/// The generator is wired into the codegen verb and its dry run is clean.
#[test]
fn Codegen_DryRun_Unchanged() {
	let Root = Root();

	let Wired = All::Operations.iter().any(|(Name, Operation)| {
		*Name == "Transport" && *Operation == Verb::Enum::Transport
	});

	assert!(Wired, "Transport is in Codegen::All::Operations");

	let Rust_Path = Root
		.join("Element/Mountain/Configuration/Generated/Transport/Manifest.rs");

	let Ts_Path =
		Root.join("Element/Wind/Source/Transport/Generated/Manifest.ts");

	let Rust_Before = std::fs::read(&Rust_Path).expect("Rust manifest bytes");

	let Ts_Before = std::fs::read(&Ts_Path).expect("TS manifest bytes");

	let Changed =
		Run::Fn(&Root, Verb::Enum::Transport, true).expect("transport dry run");

	assert!(
		!Changed,
		"transport manifest is out of date; run `Maintain Codegen Transport`"
	);

	assert_eq!(
		Rust_Before,
		std::fs::read(&Rust_Path).expect("Rust manifest bytes after"),
		"dry run leaves the Rust manifest unchanged"
	);

	assert_eq!(
		Ts_Before,
		std::fs::read(&Ts_Path).expect("TS manifest bytes after"),
		"dry run leaves the TS manifest unchanged"
	);

	let Changed = TransportCodegen::Fn(&Root, true).expect("transport dry run");

	assert!(!Changed, "Codegen::Transport::Fn reports no change");
}
