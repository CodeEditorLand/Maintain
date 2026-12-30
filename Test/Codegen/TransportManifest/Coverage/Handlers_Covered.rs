//! # Test::Codegen::TransportManifest::Coverage::Handlers_Covered: Every HandlerRegistry row is referenced by a manifest entry.

/// Every HandlerRegistry row is referenced by a manifest entry.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Handlers::Fn();

	assert_eq!(Rows.len(), Policy::Pin::HandlerCount::Const, "handler rows");

	let Referenced:BBTreeSet<&str> =
		Model.Entries.iter().map(|Each| Each.Handler.Wire.as_str()).collect();

	for Row in &Rows {
		assert!(
			Referenced.contains(Row.WireName.as_str()),
			"handler {} is not referenced by any manifest entry",
			Row.WireName
		);
	}

	assert_eq!(Rows.len(), 287, "287 HandlerRegistry rows covered");
}

use std::{
	path::{Path, PathBuf},
	sync::OnceLock,
};

use bbtree::unsync::BBTreeSet;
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
