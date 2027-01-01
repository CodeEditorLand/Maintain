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
//! - `MUST` resolve every wire from the `DefineSkyEvents` table through
//!   `DeriveChannel::Channel::Extract::Fn::Fn`, never from a literal or a regex
//!   over the file text (mechanism: the `Mirror::Rows::Fn` call).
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
	let Events = ::DeriveChannel::SkyEvent::Spelled::Fn(LandRoot)?;

	let Channels = super::super::super::Mirror::Rows::Fn(
		LandRoot,
		ChannelSource::Const,
		ChannelMacro::Const,
		"channel",
	)?;

	let At = LandRoot.join(ChannelSource::Const);

	let Text = super::super::super::Read::Fn(&At)?;

	let (Aliases, Predicates, ..) =
		::DeriveChannel::Channel::Extract::RouteTable::Fn::Fn(
			LandRoot,
			&Text,
			ChannelSource::Const,
		)
		.map_err(|Each| RuntimeErrorEnum::Manifest(Each.join("; ")))?;

	let KnownChannel = |Name: &str| -> bool {
		Channels.iter().any(|Each| Each.Wire.split(':').next() == Some(Name))
			|| Aliases.iter().any(|Each| Each.Channel == Name)
			|| Predicates.iter().any(|Each| Each.Prefix == Name)
	};

	let EmittedWire =
		|Wire: &str| -> bool { Emitted.iter().any(|Each| Each.Name == Wire) };

	let mut Out: Vec<Row> = Vec::with_capacity(Bindings::Const.len());

	for Each in Bindings::Const {
		if !KnownChannel(Each.Channel) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"{}: unknown channel `{}` for `{}::{}`",
				ChannelSource::Const,
				Each.Channel,
				Each.Channel,
				Each.Event
			)));
		}

		let Wire = Events
			.iter()
			.find(|Event| Event.Variant == Each.Variant)
			.map(|Event| Event.Wire.clone())
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"{}: unknown SkyEvent variant `{}` for `{}::{}`",
					SkyEventSource::Const,
					Each.Variant,
					Each.Channel,
					Each.Event
				))
			})?;

		if !EmittedWire(&Wire) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"{}: no Mountain emitter for `{}` (`{}::{}`)",
				Wire, Wire, Each.Channel, Each.Event
			)));
		}

		Out.push(Row {
			Channel: Each.Channel.to_string(),

			Event: Each.Event.to_string(),

			Variant: Each.Variant.to_string(),

			Wire,
		});
	}

	Ok(Out)
}

use std::path::Path;

use ::DeriveSkyChannel::SkyChannel::Project::Channel as ChannelRow;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::{
	Bindings,
	Constants::{ChannelMacro, ChannelSource, SkyEventSource},
	Row::ChannelEventRowRow as Row,
};
