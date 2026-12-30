//! # Test::Codegen::TransportManifest::Support::Protocol: The derived 172/1037/565/3 protocol tables.

/// The derived 172/1037/565/3 protocol tables.
pub(crate) fn Fn() -> Extract::Record::Protocol::Struct {
	Extract::Entry::Protocol::Fn(&crate::Support::Root::Fn())
		.expect("derived protocol rows")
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
