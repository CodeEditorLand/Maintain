//! # Derive::Transport::Fn: Derive the transport manifest rows from the source tables.
//!
//! ## Contract
//!
//! - `Fn`: Derive the transport manifest rows from the source tables.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport`; the parent module owns the shared
//!   contract.

/// Derive the transport manifest rows from the source tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source is unreadable, malformed or
/// inconsistent, when the Vine proto/RPC parity fails, or when the derived
/// manifest does not validate.
pub fn Fn(LandRoot:&Path) -> Type<Project::Model::Struct> {

	let Knowledge = LandRoot.join(Transport_Path::StorePath::Const);

	let RestChannels = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"channels",

		Store::Contract::Channel::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestProxies = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"proxies",

		Store::Contract::Proxy::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestServices = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"services",

		Store::Contract::Service::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestSchemas = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"schemas",

		Store::Contract::Schema::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestSurfaces = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"surfaces",

		Store::Inventory::Surface::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestEvents = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"events",

		Store::Lifecycle::Event::Read,
	)
	.map_err(Enum::Manifest)?;

	let RestCommands = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,

		"commands",

		Store::Contract::Command::Read,
	)
	.map_err(Enum::Manifest)?;

	let Handlers = Extract::Entry::Handlers::Fn(LandRoot)?;

	let ReverseRows = Extract::Entry::Reverse::Fn(LandRoot)?;

	let Water = Extract::Entry::WaterRPC::Fn(LandRoot)?;

	let WaterRoutes = Extract::Entry::WaterRoute::Fn(LandRoot)?;

	let ChannelServer = Extract::Entry::ChannelServer::Fn(LandRoot)?;

	let MethodInventoryText = std::fs::read_to_string(
		LandRoot.join(Transport_Path::MainThreadProtocolPath::Const),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"transport: cannot read `{}`: {Why}",

			Transport_Path::MainThreadProtocolPath::Const
		))
	})?;

	let MethodInventory = crate::Derive::Relay::Source::MainContext::Fn::Fn(
		&MethodInventoryText,

		Transport_Path::MainThreadProtocolPath::Const,
	)
	.map_err(|Errors| {
		Enum::Manifest(format!("transport: {}", Errors.join("; ")))
	})?;

	let ClaimText = std::fs::read_to_string(
		LandRoot.join(Transport_Path::EffectClaimsPath::Const),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"transport: cannot read `{}`: {Why}",

			Transport_Path::EffectClaimsPath::Const
		))
	})?;

	let ClaimRows = crate::Derive::Relay::Source::Claims::Fn(
		&ClaimText,

		Transport_Path::EffectClaimsPath::Const,
	)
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

	let HandlerByWire:BBTreeMap<&str, &Extract::Record::Handler::Struct> =
		Handlers.iter().map(|Each| (Each.WireName.as_str(), Each)).collect();

	let mut PrefixMethods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut IPCWires:BBTreeSet<String> = BBTreeSet::new();

	// --- Common IPC channels: one ChannelCall entry and one prefix channel ---
	for Variant in Common::IPC::Channel::Enum::All() {
		let Wire = Variant.AsStr().to_string();

		let (Prefix, Method) = match Wire.split_once(':') {
			Some((Head, Tail)) => (Head.to_string(), Tail.to_string()),

			None => (Wire.clone(), Wire.clone()),
		};

		PrefixMethods.entry(Prefix.clone()).or_default().push(Method);

		IPCWires.insert(Wire.clone());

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

					Policy::Handler::Unhandled::Const,

					Policy::Handler::Unhandled::Const,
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

			ChannelID:Some(ChannelID::New(format!("IPC/{Prefix}"))),

			Cancellation:Cancellation::None(),

			Priority:Variant.Priority(),

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriIPC, Wire::gRPCWeb, Wire::gRPCNative],
		};

		Row.EffectClaim = Project::Claim::ClaimFor::Fn(&Row, &Claims);

		Entries.push(Row);
	}

	// --- Handler-only wires: one Request entry per HandlerRegistry row not in
	// the Common IPC registry ---
	for Row in &Handlers {
		if IPCWires.contains(&Row.WireName) {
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

			ChannelID:None,

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriIPC, Wire::gRPCWeb, Wire::gRPCNative],
		};

		EntryRow.EffectClaim = Project::Claim::ClaimFor::Fn(&EntryRow, &Claims);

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

				Policy::Handler::SkyEventModule::Const,

				Variant.Name().to_string(),
			),

			EffectClaim:None,

			ChannelID:None,

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriEvents, Wire::gRPCWeb, Wire::gRPCNative],
		};

		Row.EffectClaim = Project::Claim::ClaimFor::Fn(&Row, &Claims);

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

			Wire:Wire::gRPCNative,

			Shape:ShapeRef::New(Row.Shape.clone(), SchemaID, ShapeSource::Rest),

			Proxy:Some(ProxyRef::New(ProxyID, Interface)),

			Handler:HandlerRef::New(
				Row.Key.clone(),

				Policy::Handler::ReverseModule::Const,

				Row.Key.clone(),
			),

			EffectClaim:None,

			ChannelID:Some(ChannelID::New("Reverse")),

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::ExtHostMain,

			Transports:vec![Wire::gRPCNative, Wire::gRPCWeb],
		};

		EntryRow.EffectClaim = Project::Claim::ClaimFor::Fn(&EntryRow, &Claims);

		Entries.push(EntryRow);
	}

	Channels.push(Channel {
		ID:ChannelID::New("Reverse"),

		Wire:Wire::gRPCNative,

		NumericID:0,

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
			ID:ChannelID::New(format!("IPC/{Prefix}")),

			Wire:Wire::TauriIPC,

			NumericID:0,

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
	let mut MethodsByShape:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Row in &Water.Methods {
		if Row.Method.is_empty() {
			continue;
		}

		MethodsByShape
			.entry(Row.Shape.clone())
			.or_default()
			.push(Row.Method.clone());
	}

	let GapReasons:BBTreeMap<String, String> = Water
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
			ID:ChannelID::New(format!("ExtHostRPC/{}", Row.Shape)),

			Wire:Wire::gRPCNative,

			NumericID:0,

			Kind:ChannelKind::Call,

			Methods,

			Events:Vec::new(),

			Proxy:None,

			Handler:Some(HandlerRef::New(
				Row.Surface.clone(),

				Policy::Handler::WaterModule::Const,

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

			Wire:Wire::gRPCNative,

			Shape:ShapeRef::New(
				Row.Method.clone(),

				Row.Shape.clone(),

				ShapeSource::Water,
			),

			Proxy:None,

			Handler:HandlerRef::New(
				Row.Surface.clone(),

				Policy::Handler::WaterModule::Const,

				"Dispatch",
			),

			EffectClaim:None,

			ChannelID:Some(ChannelID::New(format!("ExtHostRPC/{}", Row.Shape))),

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::gRPCNative, Wire::gRPCWeb],
		};

		EntryRow.EffectClaim = Project::Claim::ClaimFor::Fn(&EntryRow, &Claims);

		Entries.push(EntryRow);
	}

	// --- Vine parity: the Water RPC shape set, Vine's handler shapes and the
	// proto rpc names are one authority ---
	let WaterShapes:BBTreeSet<String> =
		Water.Handlers.iter().map(|Each| Each.Shape.clone()).collect();

	let VineShapes:BBTreeSet<String> =
		Extract::Entry::VineShapes::Fn(LandRoot)?.into_iter().collect();

	let ProtoShapes:BBTreeSet<String> =
		Extract::Entry::ProtoShapes::Fn(LandRoot)?.into_iter().collect();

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

	// --- MainThreadProtocol inventory cross-check: every shape with methods
	// has a channel or is a gap and every method has a dispatch row ---
	let DispatchSet:BBTreeSet<(String, String)> = Water
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	let ChannelIDs:BBTreeSet<String> =
		Channels.iter().map(|Each| Each.ID.AsStr().to_string()).collect();

	for (Shape, Methods) in &MethodInventory.Shapes {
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
	let Vanilla:BBTreeSet<String> =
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
			format!("NoIPCChannel:{Prefix}")
		};

		Classified.push(ClassifiedRow {
			Source:String::from("ChannelServer"),

			ID:Name.clone(),

			Reason,
		});
	}

	for &(Channel, _) in Common::IPC::ChannelStub::Table::Const {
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
	let ReverseShapes:BBTreeSet<String> =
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
	let Names = Project::Claim::ClaimNames::Fn(&Entries, &Channels);

	for (Domain, Method, Kind) in &Claims {
		if Project::Claim::ClaimMatches::Fn(Method, &Names) {
			continue;
		}

		let Reason = match Kind.as_str() {
			"Exact" => Policy::Claim::ClaimUnreferenced::Const,

			_ => Policy::Claim::ClaimPattern::Const,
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

	Ok(Project::Model::Struct { Entries, Channels, Classified })
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Common::{
	IPC::Channel::Priority,
	Transport::Manifest::Entry::{
		Backpressure,
		Cancellation,
		Channel,
		ChannelID,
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

use crate::{
	Derive::Transport::{
		Extract,
		Path as Transport_Path,
		Policy,
		Project,
		Project::Classified::Struct as ClassifiedRow,
	},
	Runtime::Error::{Enum, Result::Type},
};
