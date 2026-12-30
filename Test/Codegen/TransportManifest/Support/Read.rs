//! # Test::Codegen::TransportManifest::Support::Read: Read one file, failing loudly when it is absent.

/// Read one file, failing loudly when it is absent.
pub(crate) fn Fn(Path:&Path) -> String {
	std::fs::read_to_string(Path).unwrap_or_else(|Cause| {
		panic!("{} unreadable: {Cause}", Path.display())
	})
}

use std::{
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
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::{All, Run, Verb};
use ::CodegenTransport::Output::Transport as TransportCodegen;
use ::Derive::{Relay};
use ::DeriveTransport::{Transport, Transport::{Extract, Policy, Project}};
