//! # Codegen::Sync::ChannelEvent: the Wind channel-event bridge from derived facts
//!
//! ## Contract
//!
//! - `Rows(LandRoot:&Path, Emitted:&[Channel::Struct]) -> Type<Vec<Row>>`:
//!   resolve the authored channel-event policy bindings against the Sky event
//!   table (`SkyEvent.rs` variant → wire), the channel registry (`Channel.rs`
//!   channels plus `Route` aliases/predicates) and the Mountain `sky://` emit
//!   set, returning one row per binding.
//! - `Fn(LandRoot:&Path, Emitted:&[Channel::Struct]) -> Type<Artefact>`: render
//!   `Element/Wind/Source/IPC/Generated/ChannelEvent.ts` from `Rows`.
//! - `MUST` resolve every wire from the `DefineSkyEvents` table through
//!   `Derive::Channel::Extract::Fn`, never from a literal or a regex over the
//!   file text (mechanism: the `Mirror::Rows::Fn` call).
//! - `MUST` refuse a binding whose SkyEvent variant, channel name or emitted
//!   wire is unknown, naming the binding (mechanism: the three checks in
//!   `Rows`).
//! - `MUST NOT` own payload reshapers; `ChannelEvent.ts` keeps the `Map`
//!   functions as authored policy and merges them over these rows.
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The channel → event-method → SkyEvent-variant binding is authored policy
//!   (`Bindings`); only the wire, channel existence and emitter existence are
//!   derived. No source carries the semantic method-to-event name.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the wire spelling and the emitter check are derived facts, so a
//! renamed Sky event or removed Mountain emit fails generation instead of
//! silently leaving a dead subscription in Wind.

use std::path::Path;

use crate::{
	Derive::{
		Channel::Project::Event,
		SkyChannel::Project::Channel as ChannelRow,
	},
	Runtime::Error::{Enum, Result::Type},
};

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
const ChannelSource:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// The single source of truth for the Sky event registry.
const SkyEventSource:&str =
	"Element/Common/Configuration/Source/IPC/SkyEvent.rs";

/// The macro that declares the channel variant-to-wire table.
const ChannelMacro:&str = "DefineChannels";

/// The macro that declares the Sky event variant-to-wire table.
const SkyEventMacro:&str = "DefineSkyEvents";

/// The generated TypeScript mirror of the channel-event bridge rows.
const Destination:&str = "Element/Wind/Source/IPC/Generated/ChannelEvent.ts";

/// One authored channel-event binding; the wire is resolved from `SkyEvent.rs`.
struct Binding {

	/// The Wind channel name the renderer service subscribes on.
	Channel:&'static str,

	/// The channel event method name.
	Event:&'static str,

	/// The `SkyEvent::Enum` variant emitted by Mountain.
	Variant:&'static str,
}

/// The authored semantic bindings (channel → event method → Sky event variant).
const Bindings:&[Binding] = &[
	Binding {

		Channel:"configuration",

		Event:"onDidChangeConfiguration",

		Variant:"ConfigurationChanged",
	},

	Binding {

		Channel:"extensions",

		Event:"onDidInstallExtension",

		Variant:"ExtensionsInstalled",
	},

	Binding {

		Channel:"extensions",

		Event:"onDidUninstallExtension",

		Variant:"ExtensionsUninstalled",
	},

	Binding {

		Channel:"lifecycle",

		Event:"onDidChangePhase",

		Variant:"LifecyclePhaseChanged",
	},

	Binding {

		Channel:"lifecycle",

		Event:"onWillShutdown",

		Variant:"LifecycleWillShutdown",
	},

	Binding {

		Channel:"localFilesystem",

		Event:"fileChange",

		Variant:"VFSFileChange",
	},

	Binding {

		Channel:"localPty",

		Event:"onProcessData",

		Variant:"TerminalData",
	},

	Binding {

		Channel:"localPty",

		Event:"onProcessExit",

		Variant:"TerminalExit",
	},

	Binding {

		Channel:"localPty",

		Event:"onProcessReady",

		Variant:"TerminalCreate",
	},

	Binding {

		Channel:"terminal",

		Event:"onTerminalCreate",

		Variant:"TerminalCreate",
	},

	Binding {

		Channel:"terminal",

		Event:"onTerminalData",

		Variant:"TerminalData",
	},

	Binding {

		Channel:"terminal",

		Event:"onTerminalExit",

		Variant:"TerminalExit",
	},

	Binding {

		Channel:"workspaces",

		Event:"onDidChangeWorkspaceFolders",

		Variant:"WorkSpacesChanged",
	},
];

/// One derived bridge row.
pub struct Row {

	/// The Wind channel name.
	pub Channel:String,

	/// The channel event method name.
	pub Event:String,

	/// The `SkyEvent::Enum` variant.
	pub Variant:String,

	/// The resolved `sky://` wire name.
	pub Wire:String,
}

/// Resolve the authored bindings against the derived tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed, a variant
/// is missing from the Sky event table, a channel is missing from the channel
/// registry or its route aliases/predicates, or a wire has no Mountain emitter.
pub fn Rows(LandRoot:&Path, Emitted:&[ChannelRow::Struct]) -> Type<Vec<Row>> {

	let Events = super::SkyEvent::Spelled(LandRoot)?;

	let Channels = super::Mirror::Rows::Fn(
		LandRoot,

		ChannelSource,

		ChannelMacro,

		"channel",
	)?;

	let At = LandRoot.join(ChannelSource);

	let Text = super::Read::Fn(&At)?;

	let (Aliases, Predicates, ..) =
		crate::Derive::Channel::Extract::RouteTable::Fn(&Text, ChannelSource)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	let KnownChannel = |Name:&str| -> bool {
		Channels.iter().any(|Each| Each.Wire.split(':').next() == Some(Name))

			|| Aliases.iter().any(|Each| Each.Channel == Name)

			|| Predicates.iter().any(|Each| Each.Prefix == Name)
	};

	let EmittedWire =
		|Wire:&str| -> bool { Emitted.iter().any(|Each| Each.Name == Wire) };

	let mut Out:Vec<Row> = Vec::with_capacity(Bindings.len());

	for Each in Bindings {
		if !KnownChannel(Each.Channel) {
			return Err(Enum::Manifest(format!(
				"{}: unknown channel `{}` for `{}::{}`",

				ChannelSource, Each.Channel, Each.Channel, Each.Event
			)));
		}

		let Wire = Events
			.iter()
			.find(|Event| Event.Variant == Each.Variant)
			.map(|Event| Event.Wire.clone())
			.ok_or_else(|| {
				Enum::Manifest(format!(
					"{}: unknown SkyEvent variant `{}` for `{}::{}`",

					SkyEventSource, Each.Variant, Each.Channel, Each.Event
				))
			})?;

		if !EmittedWire(&Wire) {
			return Err(Enum::Manifest(format!(
				"{}: no Mountain emitter for `{}` (`{}::{}`)",

				Wire, Wire, Each.Channel, Each.Event
			)));
		}

		Out.push(Row {
			Channel:Each.Channel.to_string(),

			Event:Each.Event.to_string(),

			Variant:Each.Variant.to_string(),

			Wire,
		});
	}

	Ok(Out)
}

/// Render the channel-event bridge rows as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived or the rendered
/// TypeScript does not parse.
pub fn Fn(
	LandRoot:&Path,

	Emitted:&[ChannelRow::Struct],
) -> Type<super::Artefact> {

	let Rows = Rows(LandRoot, Emitted)?;

	Ok(super::Artefact { Path:LandRoot.join(Destination), Text:Render(&Rows)? })
}

/// Render the derived rows as TypeScript.
fn Render(Rows:&[Row]) -> Type<String> {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment::Fn(
		"Channel-event bridge rows derived from SkyEvent.rs (wires),",
	));

	Out.Line(&Hosted::TS::Comment::Fn(
		"Channel.rs (channel registry + Route aliases/predicates) and Mountain",
	));

	Out.Line(&Hosted::TS::Comment::Fn(
		"sky:// emit sites. Payload reshapers (Map) stay authored in ChannelEvent.ts.",
	));

	Out.Line(&Hosted::TS::Blank::Fn());

	Out.Line(&Hosted::TS::Export::Fn(&Hosted::TS::TypeAlias::Fn(
		"ChannelEventBridgeRow",

		"{\n\treadonly Channel: string;\n}",
	)));

	Out.Line(&Hosted::TS::Blank::Fn());

	let mut Order:Vec<&str> = Vec::new();

	for Each in Rows {
		if !Order.contains(&Each.Channel.as_str()) {
			Order.push(&Each.Channel);
		}
	}

	let ChannelMembers:Vec<String> = Order
		.iter()
		.map(|Channel| {
			let EventMembers:Vec<String> = Rows
				.iter()
				.filter(|Each| Each.Channel == *Channel)
				.map(|Each| {
					Hosted::TS::Property::Fn(
						&Each.Event,

						&Hosted::TS::InlineObject::Fn(&[
							Hosted::TS::Property::Fn(
								"Channel",

								&Hosted::TS::Quote::Fn(&Each.Wire),
							),
						]),
					)
				})
				.collect();

			Hosted::TS::Property::Fn(
				Channel,

				&Hosted::TS::Object_Spaced::Fn(&EventMembers),
			)
		})
		.collect();

	Out.Line(&Hosted::TS::Export::Fn(&Hosted::TS::Const::Fn(
		"ChannelEventRows",

		Some(
			"Readonly<Record<string, Readonly<Record<string, ChannelEventBridgeRow>>>>",
		),

		&Hosted::TS::Object_Spaced::Fn(&ChannelMembers),
	)));

	let Rendered = Out.Finish();

	super::super::Table::Validate("ChannelEvent", &Rendered)
}
