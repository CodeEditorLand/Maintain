//! # Test::Knowledge::Channel::Config::NoLiveEmitter: SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.

/// SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.
///
/// Empty today: all 192 wires are represented. Add a wire here only with the
/// reason it has no live emitter.
pub(crate) const Const:&[&str] = &[];

use std::path::PathBuf;

use ::CodegenSync::Sync::Registry::{Channel as ChannelMirror, SkyEvent as SkyEventMirror};
use ::DeriveChannel::{Channel::Extract};
use ::DeriveHandler::{Handler::Extract as HandlerExtract};
use ::DeriveSkyChannel::{SkyChannel::Extract as SkyChannelExtract};
