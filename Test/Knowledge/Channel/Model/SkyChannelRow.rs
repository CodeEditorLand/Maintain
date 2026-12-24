//! # Test::Knowledge::Channel::Model::SkyChannelRow: One generated `SkyChannels.ts` row.

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{
	Codegen::Sync::{
		Registry::{Channel as ChannelMirror, SkyEvent as SkyEventMirror},
		Relative,
		Walk,
	},
	Derive::{
		Channel::Extract,
		Handler::Extract as HandlerExtract,
		SkyChannel::Extract as SkyChannelExtract,
	},
};

/// One generated `SkyChannels.ts` row.
pub(crate) struct Struct {
	/// The `sky://` channel wire.
	pub(crate) Name:String,

	/// The Mountain or Vine files the channel is emitted from.
	pub(crate) EmittedFrom:Vec<String>,

	/// Whether Sky listens for the channel.
	pub(crate) ListenedFromSky:bool,
}
