//! # Test::Codegen::TransportManifest::Support::Handlers: The derived HandlerRegistry rows.

/// The derived HandlerRegistry rows.
pub(crate) fn Fn() -> Vec<Extract::Record::Handler::Struct> {
	Extract::Entry::Handlers::Fn(&crate::Support::Root::Fn())
		.expect("handler rows")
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
