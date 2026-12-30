//! # Test::Codegen::TransportManifest::Coverage::Handlers_Covered: Every HandlerRegistry row is referenced by a manifest entry.

/// Every HandlerRegistry row is referenced by a manifest entry.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Handlers::Fn();

	let Expected:BBTreeSet<String> = Rows
		.iter()
		.map(|Row| Row.WireName.clone())
		.collect();

	let Actual:BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| {
			Each.Handler.Module != Policy::Handler::Unhandled::Const
				&& Each.Handler.Module != Policy::Handler::ReverseModule::Const
				&& Each.Handler.Module != Policy::Handler::SurfaceModule::Const
				&& Each.Handler.Module != Policy::Handler::SkyEventModule::Const
		})
		.map(|Each| Each.Handler.Wire.clone())
		.collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "HandlerRegistry rows")
		.expect("every HandlerRegistry row is referenced by a manifest entry");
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
