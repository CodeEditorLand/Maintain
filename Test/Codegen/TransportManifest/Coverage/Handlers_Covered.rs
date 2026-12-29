//! # Test::Codegen::TransportManifest::Coverage::Handlers_Covered: Every HandlerRegistry row is referenced by a manifest entry.

/// Every HandlerRegistry row is referenced by a manifest entry.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Handlers::Fn();

	assert_eq!(Rows.len(), Policy::Pin::HandlerCount::Const, "handler rows");

	let Referenced:BTreeSet<&str> =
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
