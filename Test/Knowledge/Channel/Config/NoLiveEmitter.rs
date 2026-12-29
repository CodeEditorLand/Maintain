//! # Test::Knowledge::Channel::Config::NoLiveEmitter: SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.

/// SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.
///
/// Empty today: all 192 wires are represented. Add a wire here only with the
/// reason it has no live emitter.
pub(crate) const Const:&[&str] = &[];

use std::{collections::BTreeSet, path::PathBuf};
use ::Codegen::Sync::Registry::Channel as ChannelMirror;
use ::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use ::Codegen::Sync::Relative;
use ::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
