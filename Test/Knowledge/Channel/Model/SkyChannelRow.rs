//! # Test::Knowledge::Channel::Model::SkyChannelRow: One generated `SkyChannels.ts` row.

/// One generated `SkyChannels.ts` row.
pub(crate) struct Struct {
	/// The `sky://` channel wire.
	pub(crate) Name:String,

	/// The Mountain or Vine files the channel is emitted from.
	pub(crate) EmittedFrom:Vec<String>,

	/// Whether Sky listens for the channel.
	pub(crate) ListenedFromSky:bool,
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
