//! # Test::Codegen::TransportManifest::Support::Reverse: The 688 reverse rows.

/// The 688 reverse rows.
pub(crate) fn Fn() -> Vec<LibraryMaintain::Derive::Reverse::Project::Route::Struct::Struct> {
	Extract::Entry::Reverse::Fn(&crate::Support::Root::Fn())
		.expect("reverse rows")
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;
