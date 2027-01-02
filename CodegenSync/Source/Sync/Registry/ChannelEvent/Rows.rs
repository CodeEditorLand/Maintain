//! # CodegenSync::Sync::Registry::ChannelEvent::Rows: resolve the authored bindings against the derived tables
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Emitted:&[Channel::Struct]) ->
//!   Type<Vec<Row::ChannelEventRowRow>>`: resolve the authored channel-event
//!   policy bindings against the Sky event table (`SkyEvent.rs` variant →
//!   wire), the channel registry (`Channel.rs` channels plus `Route`
//!   aliases/predicates) and the Mountain `sky://` emit set, returning one row
//!   per binding.
//! - `MUST` resolve every binding and wire from
//!   `Common::IPC::Descriptor::Table::{Events,Channels,Routes,Bindings}`, never
//!   from a local list or a source-text scan.
//! - `MUST` refuse a binding whose SkyEvent variant, channel name or emitted
//!   wire is unknown, naming the binding (mechanism: the three checks).

/// Resolve the authored bindings against the derived tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed, a variant
/// is missing from the Sky event table, a channel is missing from the channel
/// registry or its route aliases/predicates, or a wire has no Mountain emitter.
pub fn Fn(
	LandRoot: &Path,

	Emitted: &[ChannelRow::ProjectChannelRow],
) -> ErrorResultType<Vec<Row>> {
	let Events = Common::IPC::Descriptor::Table::Events();

	let Channels = Common::IPC::Descriptor::Table::Channels();

	let Routes = Common::IPC::Descriptor::Table::Routes();

	let Bindings = Common::IPC::Descriptor::Table::Bindings();

	let KnownChannel = |Name: &str| -> bool {
		Channels.iter().any(|Each| Each.Wire.split(':').next() == Some(Name))
			|| Routes.iter().any(|Each| match Each.Route {
				Some(Common::IPC::Descriptor::Route::Alias { Channel, .. }) => Channel == Name,
				Some(Common::IPC::Descriptor::Route::Predicate { Prefix }) => Prefix == Name,
				_ => false,
			})
	};

	let EmittedWire =
		|Wire: &str| -> bool { Emitted.iter().any(|Each| Each.Name == Wire) };

	let mut Out: Vec<Row> = Vec::with_capacity(Bindings.len());

	for Each in Bindings {
		let Some(Common::IPC::Descriptor::Binding::ChannelEvent {
			Channel,
			Event,
			Wire,
		}) = Each.Binding
		else {
			continue;
		};

		if !KnownChannel(Channel) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"{}: unknown channel `{}` for `{}::{}`",
				ChannelSource::Const,
				Channel,
				Channel,
				Event
			)));
		}

		let Variant = Events
			.iter()
			.find(|EventRow| EventRow.Wire == Wire)
			.map(|EventRow| EventRow.Variant)
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"{}: unknown SkyEvent wire `{}` for `{}::{}`",
					SkyEventSource::Const,
					Wire,
					Channel,
					Event
				))
			})?;

		if !EmittedWire(Wire) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"{}: no Mountain emitter for `{}` (`{}::{}`)",
				Wire, Wire, Channel, Event
			)));
		}

		Out.push(Row {
			Channel: Channel.to_string(),

			Event: Event.to_string(),

			Variant: Variant.to_string(),

			Wire: Wire.to_string(),
		});
	}

	Ok(Out)
}

use std::path::Path;

use ::DeriveSkyChannel::SkyChannel::Project::Channel as ChannelRow;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::{
	Constants::{ChannelSource, SkyEventSource},
	Row::ChannelEventRowRow as Row,
};
