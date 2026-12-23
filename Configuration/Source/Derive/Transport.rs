//! # Derive::Transport: derive the transport manifest rows from the source tables
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Project::Model>`: derives one transport
//!   manifest from the existing source tables, reusing their row types and
//!   readers instead of a parallel hand list:
//!   - `Common::IPC::Channel::Enum::All()` (572 wires, their priority lane and
//!     `Channel::Route`/`ChannelStub::Table` policy) and
//!     `Common::IPC::SkyEvent::Enum::All()` (186 wires);
//!   - the Rest fact tree through `Build::Fact::Read` (`channels`, `proxies`,
//!     `services`, `schemas`, `surfaces`, `events`, `commands`), with the
//!     `channels` rows resolved against `ChannelServer::CHANNELS`, the
//!     `proxies` rows giving each reverse route its `ProxyRef`, the `schemas`
//!     rows giving its `ShapeRef::SchemaId`, the `services`/`events` rows
//!     giving each classified channel its service and event count, and the
//!     `surfaces`/`commands` rows classified as inventory facts;
//!   - `Generated/ReverseRoutes.ts` through `Extract::Reverse` (688 rows: 347
//!     notifications and 341 requests over 684 keys);
//!   - `Generated/Water/RPC.rs` through `Extract::WaterRpc` (172 handlers, 1037
//!     methods, 565 dispatch rows, 3 gaps), `Generated/Water/Route.rs` through
//!     `Extract::WaterRoute` (every `ROUTES` row; 176 at HEAD) and the
//!     generated `MainContext.ts` through `Derive::Relay::MainContext` (89
//!     shapes, 565 methods) as the coverage cross-check;
//!   - `Generated/RPC.rs` and `Generated/Water.proto` of Vine through
//!     `Extract::VineShapes`/`Extract::ProtoShapes` as parity inputs for the
//!     Water RPC handler table;
//!   - `HandlerRegistry.json` through `Extract::Handlers` (287 rows) and
//!     `Generated/Rest/EffectClaims.rs` through `Derive::Relay::Claims` (659
//!     rows);
//!   - `ChannelServer::Registry::CHANNELS` through `Extract::ChannelServer` (76
//!     pairs).
//! - `Entries`: one row per IPC channel (572), one per handler-only wire (114),
//!   one per Sky event (186), one per reverse route (688) and one per Water RPC
//!   dispatch (565); an IPC row's `Handler` is the HandlerRegistry row for its
//!   wire, or the `Unhandled` marker when none exists.
//! - `Channels`: one `IPC/<prefix>` call channel per Common IPC prefix (98),
//!   the `Reverse` duplex channel, and one `ExtHostRPC/<Shape>` call channel
//!   per Water RPC handler with method rows (167); a shape with no methods is
//!   classified, never emitted as an empty channel.
//! - `Classified`: every source row that is not a manifest row: Water RPC
//!   gaps/empty shapes, Water route rows, ChannelServer pairs with no IPC
//!   prefix, ChannelStub rows, Rest channels without a ChannelServer route,
//!   proxies without a reverse route, surface/command inventory facts,
//!   MainContext rows without a channel/dispatch row, and effect claims that
//!   name no manifest row (pattern claims classified by kind, exact claims as
//!   unreferenced).
//! - `MUST` refuse a duplicate entry/channel id, an unresolved `ChannelId` or
//!   any malformed row: the model is validated with
//!   `Common::Transport::Manifest::Validate::Manifest` before it is returned
//!   (mechanism: `Result`).
//! - `MUST` refuse a Vine RPC shape or proto rpc set that differs from the
//!   Water RPC handler shape set: the three generated tables are one authority
//!   and drift is an error, never a second manifest row set (mechanism: set
//!   equality).
//! - Refuses an unreadable source, a malformed fact, an unparseable table or a
//!   validation failure as `Enum::Manifest` naming the cause.
//!
//! ## Limits
//!
//! - `MainContext.ts` is read through `Derive::Relay::MainContext`; its
//!   shape/method rows are a cross-check, so the ExtHostRPC channel methods
//!   come from `Water/RPC.rs` `METHODS` only and are not duplicated from the
//!   MainContext table.
//! - `Vine/Generated/RPC.rs` and `Vine/Generated/Water.proto` are parity
//!   inputs, not a second row source; the manifest's ExtHostRPC rows come from
//!   the Water RPC tables they mirror.
//! - An IPC wire with no HandlerRegistry row is still a manifest row, with the
//!   `Unhandled` handler marker; it is not an error.
//! - Water route rows are route-selection facts, not callable rows; they are
//!   classified by kind, never emitted as entries.
//! - A `Prefix`, `Suffix` or `Gate` effect claim cannot name one transport row
//!   and is classified as a pattern; an exact claim that names no manifest row
//!   is classified as unreferenced.
//! - Reads the generated fact/table trees at derivation time; does not
//!   dispatch, encode or prove a handler executes.
//!
//! Because: the manifest is one projection of the tables that already own the
//! transport facts, so `Codegen::Transport`, `Gate::Codegen_Check` and the
//! Maintain coverage tests compare the same rows.

pub mod Extract;

pub mod Policy;

pub mod Project;

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Common::{
	IPC::Channel::Priority,
	Transport::Manifest::Entry::{
		Backpressure,
		Cancellation,
		Channel,
		ChannelId,
		ChannelKind,
		Direction,
		Entry,
		HandlerRef,
		Kind,
		Plane,
		ProxyRef,
		Reconnect,
		ShapeRef,
		ShapeSource,
		Wire,
	},
};
use Project::Classified as ClassifiedRow;

use crate::Runtime::Error::{Enum, Result::Type};

/// The store path used to locate the generated fact tree.
const StorePath:&str = "Target/Knowledge.redb";

/// The generated MainContext table.
const MainContextPath:&str =
	"Element/Cocoon/Configuration/Generated/MainContext.ts";

/// The generated Mountain effect claim table.
const EffectClaimsPath:&str =
	"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs";

/// Derive the transport manifest rows from the source tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source is unreadable, malformed or
/// inconsistent, when the Vine proto/RPC parity fails, or when the derived
/// manifest does not validate.
pub fn Fn(LandRoot:&Path) -> Type<Project::Model> {
	let Knowledge = LandRoot.join(StorePath);

	let RestChannels =
		crate::Build::Fact::Read(&Knowledge, "channels", Store::Channel::Read)
			.map_err(Enum::Manifest)?;

	let RestProxies =
		crate::Build::Fact::Read(&Knowledge, "proxies", Store::Proxy::Read)
			.map_err(Enum::Manifest)?;

	let RestServices =
		crate::Build::Fact::Read(&Knowledge, "services", Store::Service::Read)
			.map_err(Enum::Manifest)?;

	let RestSchemas =
		crate::Build::Fact::Read(&Knowledge, "schemas", Store::Schema::Read)
			.map_err(Enum::Manifest)?;

	let RestSurfaces =
		crate::Build::Fact::Read(&Knowledge, "surfaces", Store::Surface::Read)
			.map_err(Enum::Manifest)?;

	let RestEvents =
		crate::Build::Fact::Read(&Knowledge, "events", Store::Event::Read)
			.map_err(Enum::Manifest)?;

	let RestCommands =
		crate::Build::Fact::Read(&Knowledge, "commands", Store::Command::Read)
			.map_err(Enum::Manifest)?;

	let Handlers = Extract::Handlers(LandRoot)?;

	let ReverseRows = Extract::Reverse(LandRoot)?;

	let Water = Extract::WaterRpc(LandRoot)?;

	let WaterRoutes = Extract::WaterRoute(LandRoot)?;

	let ChannelServer = Extract::ChannelServer(LandRoot)?;

	let MainContextText = std::fs::read_to_string(
		LandRoot.join(MainContextPath),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"transport: cannot read `{MainContextPath}`: {Why}"
		))
	})?;

	let MainContext = crate::Derive::Relay::MainContext::Fn(
		&MainContextText,
		MainContextPath,
	)
	.map_err(|Errors| {
		Enum::Manifest(format!("transport: {}", Errors.join("; ")))
	})?;

	let ClaimText = std::fs::read_to_string(LandRoot.join(EffectClaimsPath))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"transport: cannot read `{EffectClaimsPath}`: {Why}"
			))
		})?;

	let ClaimRows =
		crate::Derive::Relay::Claims::Fn(&ClaimText, EffectClaimsPath)
			.map_err(|Errors| {
				Enum::Manifest(format!("transport: {}", Errors.join("; ")))
			})?;

	let mut Claims:Vec<(String, String, String)> = ClaimRows
		.iter()
		.map(|Each| {
			(Each.Domain.clone(), Each.Pattern.clone(), Each.Kind.clone())
		})
		.collect();

	Claims.sort();

	Claims.dedup();

	let mut Entries:Vec<Entry> = Vec::new();

	let mut Channels:Vec<Channel> = Vec::new();

	let mut Classified:Vec<ClassifiedRow> = Vec::new();

	let HandlerByWire:BTreeMap<&str, &Extract::Handler> =
		Handlers.iter().map(|Each| (Each.WireName.as_str(), Each)).collect();

	let mut PrefixMethods:BTreeMap<String, Vec<String>> = BTreeMap::new();

	let mut IpcWires:BTreeSet<String> = BTreeSet::new();

	// --- Common IPC channels: one ChannelCall entry and one prefix channel ---
	for Variant in Common::IPC::Channel::Enum::All() {
		let Wire = Variant.AsStr().to_string();

		let (Prefix, Method) = match Wire.split_once(':') {
			Some((Head, Tail)) => (Head.to_string(), Tail.to_string()),

			None => (Wire.clone(), Wire.clone()),
		};

		PrefixMethods.entry(Prefix.clone()).or_default().push(Method);

		IpcWires.insert(Wire.clone());

		let Handler = match HandlerByWire.get(Wire.as_str()) {
			Some(Row) => {
				HandlerRef::New(
					Wire.clone(),
					Row.Module.clone(),
					Row.FunctionName.clone(),
				)
			},

			None => {
				HandlerRef::New(
					Wire.clone(),
					Policy::Unhandled,
					Policy::Unhandled,
				)
			},
		};

		let mut Row = Entry {
			ID:format!("IPC/{Wire}"),

			Kind:Kind::ChannelCall,

			Direction:Direction::ClientToHost,

			Wire:Wire::TauriIPC,

			Shape:ShapeRef::None(),

			Proxy:None,

			Handler,

			EffectClaim:None,

			ChannelId:Some(ChannelId::New(format!("IPC/{Prefix}"))),

			Cancellation:Cancellation::None(),

			Priority:Variant.Priority(),

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriIPC, Wire::GrpcWeb, Wire::GrpcNative],
		};

		Row.EffectClaim = Project::ClaimFor(&Row, &Claims);

		Entries.push(Row);
	}

	// --- Handler-only wires: one Request entry per HandlerRegistry row not in
	// the Common IPC registry ---
	for Row in &Handlers {
		if IpcWires.contains(&Row.WireName) {
			continue;
		}

		let mut EntryRow = Entry {
			ID:format!("Handler/{}", Row.WireName),

			Kind:Kind::Request,

			Direction:Direction::ClientToHost,

			Wire:Wire::TauriIPC,

			Shape:ShapeRef::None(),

			Proxy:None,

			Handler:HandlerRef::New(
				Row.WireName.clone(),
				Row.Module.clone(),
				Row.FunctionName.clone(),
			),

			EffectClaim:None,

			ChannelId:None,

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriIPC, Wire::GrpcWeb, Wire::GrpcNative],
		};

		EntryRow.EffectClaim = Project::ClaimFor(&EntryRow, &Claims);

		Entries.push(EntryRow);
	}

	// --- Common Sky events: one Event entry per wire ---
	for Variant in Common::IPC::SkyEvent::Enum::All() {
		let Wire = Variant.AsStr().to_string();

		let mut Row = Entry {
			ID:format!("SkyEvent/{Wire}"),

			Kind:Kind::Event,

			Direction:Direction::HostToClient,

			Wire:Wire::TauriEvents,

			Shape:ShapeRef::None(),

			Proxy:None,

			Handler:HandlerRef::New(
				Wire.clone(),
				Policy::SkyEventModule,
				Variant.Name().to_string(),
			),

			EffectClaim:None,

			ChannelId:None,

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriEvents, Wire::GrpcWeb, Wire::GrpcNative],
		};

		Row.EffectClaim = Project::ClaimFor(&Row, &Claims);

		Entries.push(Row);
	}

	// --- Reverse routes: one ChannelCall/ChannelEvent entry per row and one
	// duplex channel ---
	let mut ReverseMethods:Vec<String> = Vec::new();

	let mut ReverseEvents:Vec<String> = Vec::new();

	for Row in &ReverseRows {
		let (Kind, Events) = match Row.Kind.as_str() {
			"Request" => (Kind::ChannelCall, false),

			"Notification" => (Kind::ChannelEvent, true),

			Other => {
				return Err(Enum::Manifest(format!(
					"transport: reverse route `{}` has unknown kind `{Other}`",
					Row.Key
				)));
			},
		};

		let Proxy = RestProxies.iter().find(|Each| Each.ID == Row.Shape);

		let ProxyID = Proxy
			.map(|Each| Each.ID.clone())
			.unwrap_or_else(|| Row.Shape.clone());

		let Interface = Proxy
			.map(|Each| Each.Interface.clone())
			.unwrap_or_else(|| Row.Shape.clone());

		let SchemaID = RestSchemas
			.iter()
			.find(|Each| Each.Name == Interface)
			.map(|Each| Each.ID.clone())
			.unwrap_or_default();

		match Events {
			true => ReverseEvents.push(Row.Key.clone()),

			false => ReverseMethods.push(Row.Key.clone()),
		}

		let mut EntryRow = Entry {
			ID:format!("Reverse/{}/{}", Row.Key, Row.Kind),

			Kind,

			Direction:Direction::Bidirectional,

			Wire:Wire::GrpcNative,

			Shape:ShapeRef::New(Row.Shape.clone(), SchemaID, ShapeSource::Rest),

			Proxy:Some(ProxyRef::New(ProxyID, Interface)),

			Handler:HandlerRef::New(
				Row.Key.clone(),
				Policy::ReverseModule,
				Row.Key.clone(),
			),

			EffectClaim:None,

			ChannelId:Some(ChannelId::New("Reverse")),

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::ExtHostMain,

			Transports:vec![Wire::GrpcNative, Wire::GrpcWeb],
		};

		EntryRow.EffectClaim = Project::ClaimFor(&EntryRow, &Claims);

		Entries.push(EntryRow);
	}

	Channels.push(Channel {
		ID:ChannelId::New("Reverse"),

		Wire:Wire::GrpcNative,

		NumericId:0,

		Kind:ChannelKind::Duplex,

		Methods:ReverseMethods,

		Events:ReverseEvents,

		Proxy:None,

		Handler:None,

		Cancellation:Cancellation::None(),

		Backpressure:Backpressure::None(),

		Reconnect:Reconnect::None(),
	});

	// --- Common IPC prefix channels ---
	for (Prefix, Methods) in &PrefixMethods {
		Channels.push(Channel {
			ID:ChannelId::New(format!("IPC/{Prefix}")),

			Wire:Wire::TauriIPC,

			NumericId:0,

			Kind:ChannelKind::Call,

			Methods:Methods.clone(),

			Events:Vec::new(),

			Proxy:None,

			Handler:None,

			Cancellation:Cancellation::None(),

			Backpressure:Backpressure::None(),

			Reconnect:Reconnect::None(),
		});
	}

	// --- Water RPC handler shapes: one call channel per shape with methods ---
	let mut MethodsByShape:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Row in &Water.Methods {
		if Row.Method.is_empty() {
			continue;
		}

		MethodsByShape
			.entry(Row.Shape.clone())
			.or_default()
			.push(Row.Method.clone());
	}

	let GapReasons:BTreeMap<String, String> = Water
		.Gaps
		.iter()
		.map(|Each| (Each.Surface.clone(), Each.Reason.clone()))
		.collect();

	for Row in &Water.Handlers {
		let Methods =
			MethodsByShape.get(&Row.Shape).cloned().unwrap_or_default();

		if Methods.is_empty() {
			let Reason = GapReasons
				.get(&Row.Surface)
				.cloned()
				.unwrap_or_else(|| String::from("NoMethodRows"));

			Classified.push(ClassifiedRow {
				Source:String::from("WaterRPC"),

				ID:Row.Surface.clone(),

				Reason,
			});

			continue;
		}

		Channels.push(Channel {
			ID:ChannelId::New(format!("ExtHostRPC/{}", Row.Shape)),

			Wire:Wire::GrpcNative,

			NumericId:0,

			Kind:ChannelKind::Call,

			Methods,

			Events:Vec::new(),

			Proxy:None,

			Handler:Some(HandlerRef::New(
				Row.Surface.clone(),
				Policy::WaterModule,
				"Handler",
			)),

			Cancellation:Cancellation::None(),

			Backpressure:Backpressure::None(),

			Reconnect:Reconnect::None(),
		});
	}

	for Row in &Water.Gaps {
		if Classified
			.iter()
			.any(|Each| Each.Source == "WaterRPC" && Each.ID == Row.Surface)
		{
			continue;
		}

		Classified.push(ClassifiedRow {
			Source:String::from("WaterRPC"),

			ID:Row.Surface.clone(),

			Reason:Row.Reason.clone(),
		});
	}

	// --- Water RPC dispatch rows: one ChannelCall entry per dispatch ---
	for Row in &Water.Dispatch {
		let mut EntryRow = Entry {
			ID:format!("Water/Dispatch/{}", Row.Surface),

			Kind:Kind::ChannelCall,

			Direction:Direction::ClientToHost,

			Wire:Wire::GrpcNative,

			Shape:ShapeRef::New(
				Row.Method.clone(),
				Row.Shape.clone(),
				ShapeSource::Water,
			),

			Proxy:None,

			Handler:HandlerRef::New(
				Row.Surface.clone(),
				Policy::WaterModule,
				"Dispatch",
			),

			EffectClaim:None,

			ChannelId:Some(ChannelId::New(format!("ExtHostRPC/{}", Row.Shape))),

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::GrpcNative, Wire::GrpcWeb],
		};

		EntryRow.EffectClaim = Project::ClaimFor(&EntryRow, &Claims);

		Entries.push(EntryRow);
	}

	// --- Vine parity: the Water RPC shape set, Vine's handler shapes and the
	// proto rpc names are one authority ---
	let WaterShapes:BTreeSet<String> =
		Water.Handlers.iter().map(|Each| Each.Shape.clone()).collect();

	let VineShapes:BTreeSet<String> =
		Extract::VineShapes(LandRoot)?.into_iter().collect();

	let ProtoShapes:BTreeSet<String> =
		Extract::ProtoShapes(LandRoot)?.into_iter().collect();

	if WaterShapes != VineShapes {
		return Err(Enum::Manifest(format!(
			"transport: Vine RPC handler shapes differ from Water RPC ({} vs {})",
			VineShapes.len(),
			WaterShapes.len()
		)));
	}

	if WaterShapes != ProtoShapes {
		return Err(Enum::Manifest(format!(
			"transport: Water.proto rpc names differ from Water RPC shapes ({} vs {})",
			ProtoShapes.len(),
			WaterShapes.len()
		)));
	}

	// --- Water route rows: route-selection facts, classified by kind ---
	for Row in &WaterRoutes {
		Classified.push(ClassifiedRow {
			Source:String::from("WaterRoute"),

			ID:Row.ID.clone(),

			Reason:format!("RouteMatrix:{}", Row.Kind),
		});
	}

	// --- MainContext cross-check: every shape has a channel or is a gap and
	// every method has a dispatch row ---
	let DispatchSet:BTreeSet<(String, String)> = Water
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	let ChannelIDs:BTreeSet<String> =
		Channels.iter().map(|Each| Each.ID.AsStr().to_string()).collect();

	for (Shape, Methods) in &MainContext.Shapes {
		let ID = format!("ExtHostRPC/{Shape}");

		if !ChannelIDs.contains(&ID) {
			Classified.push(ClassifiedRow {
				Source:String::from("MainContext"),

				ID:ID.clone(),

				Reason:String::from("NoChannelRow"),
			});
		}

		for Method in Methods {
			if DispatchSet.contains(&(Shape.to_string(), Method.to_string())) {
				continue;
			}

			Classified.push(ClassifiedRow {
				Source:String::from("MainContext"),

				ID:format!("{ID}/{Method}"),

				Reason:String::from("NoDispatchRow"),
			});
		}
	}

	// --- ChannelServer: a pair is an alias of an IPC prefix channel, or is
	// classified ---
	let Vanilla:BTreeSet<String> =
		ChannelServer.iter().map(|(Name, _)| Name.clone()).collect();

	for (Name, Prefix) in &ChannelServer {
		if PrefixMethods.contains_key(Prefix) {
			continue;
		}

		let Reason = if Common::IPC::Channel::Route::Predicate
			.contains(&Prefix.as_str())
		{
			format!("PredicatePrefix:{Prefix}")
		} else if let Some((_, Alias)) = Common::IPC::Channel::Route::Alias
			.iter()
			.find(|(Channel, _)| *Channel == Name.as_str())
		{
			format!("AliasPrefix:{Alias}")
		} else {
			format!("NoIpcChannel:{Prefix}")
		};

		Classified.push(ClassifiedRow {
			Source:String::from("ChannelServer"),

			ID:Name.clone(),

			Reason,
		});
	}

	for &(Channel, _) in Common::IPC::ChannelStub::Table {
		Classified.push(ClassifiedRow {
			Source:String::from("ChannelStub"),

			ID:Channel.to_string(),

			Reason:String::from("Stub"),
		});
	}

	// --- Rest channels: a ChannelServer alias, or classified with the
	// service and its upstream event count ---
	for Row in &RestChannels {
		if Vanilla.contains(&Row.ID) {
			continue;
		}

		let Events = RestEvents
			.iter()
			.filter(|Each| Each.Service == Row.Service)
			.count();

		let Service = RestServices
			.iter()
			.find(|Each| Each.ID == Row.Service || Each.Symbol == Row.Service)
			.map(|Each| Each.Symbol.clone())
			.unwrap_or_default();

		Classified.push(ClassifiedRow {
			Source:String::from("RestChannel"),

			ID:format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0)),

			Reason:format!(
				"NoChannelServerRoute; service={Service}; events={Events}"
			),
		});
	}

	// --- Rest proxies without a reverse route ---
	let ReverseShapes:BTreeSet<String> =
		ReverseRows.iter().map(|Each| Each.Shape.clone()).collect();

	for Row in &RestProxies {
		if ReverseShapes.contains(&Row.ID) {
			continue;
		}

		Classified.push(ClassifiedRow {
			Source:String::from("Proxy"),

			ID:format!("{}@{}", Row.ID, Row.Module),

			Reason:String::from("NoReverseRoute"),
		});
	}

	// --- Rest surfaces and commands are inventory facts, classified ---
	for Row in &RestSurfaces {
		Classified.push(ClassifiedRow {
			Source:String::from("Surface"),

			ID:Row.ID.clone(),

			Reason:format!(
				"SurfaceInventory:{}:{}:{}",
				Row.Mechanism, Row.Provider, Row.Status
			),
		});
	}

	for Row in &RestCommands {
		Classified.push(ClassifiedRow {
			Source:String::from("Command"),

			ID:format!("{}@{}@{}", Row.ID, Row.Module, Row.Line.unwrap_or(0)),

			Reason:String::from("CommandFact"),
		});
	}

	// --- Effect claims: resolve against the manifest names, or classify ---
	let Names = Project::ClaimNames(&Entries, &Channels);

	for (Domain, Method, Kind) in &Claims {
		if Project::ClaimMatches(Method, &Names) {
			continue;
		}

		let Reason = match Kind.as_str() {
			"Exact" => Policy::ClaimUnreferenced,

			_ => Policy::ClaimPattern,
		};

		Classified.push(ClassifiedRow {
			Source:String::from("EffectClaim"),

			ID:format!("{Domain}/{Method}/{Kind}"),

			Reason:String::from(Reason),
		});
	}

	Classified.sort_by(|Left, Right| {
		Left.Source
			.cmp(&Right.Source)
			.then(Left.ID.cmp(&Right.ID))
			.then(Left.Reason.cmp(&Right.Reason))
	});

	Classified.dedup();

	Common::Transport::Manifest::Validate::Manifest(&Entries, &Channels)
		.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	Ok(Project::Model { Entries, Channels, Classified })
}
