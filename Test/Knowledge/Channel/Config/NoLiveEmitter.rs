//! # Test::Knowledge::Channel::Config::NoLiveEmitter: SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.

/// SkyEvent wires allowed to have no live emitter in `SkyChannels.ts`.
///
/// Empty today: all 182 wires are represented. Add a wire here only with the
/// reason it has no live emitter.
pub(crate) const Const:&[&str] = &[];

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
