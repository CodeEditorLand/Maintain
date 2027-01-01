//! # Test::Codegen::TransportManifest::Coverage::Handlers_Covered: Every HandlerRegistry row is referenced by a manifest entry.

/// Every HandlerRegistry row is referenced by a manifest entry.
#[test]
fn Handlers_Covered() {
	let Model = crate::Support::Model::Fn();

	let Rows = crate::Support::Handlers::Fn();

	let Expected: BBTreeSet<String> =
		Rows.iter().map(|Row| Row.WireName.clone()).collect();

	let Actual: BBTreeSet<String> = Model
		.Entries
		.iter()
		.filter(|Each| {
			Each.Body.Handler.Module != Policy::Handler::Unhandled::Const
				&& Each.Body.Handler.Module
					!= Policy::Handler::ReverseModule::Const
				&& Each.Body.Handler.Module
					!= Policy::Handler::SurfaceModule::Const
				&& Each.Body.Handler.Module
					!= Policy::Handler::SkyEventModule::Const
		})
		.map(|Each| Each.Body.Handler.Wire.clone())
		.collect();

	crate::Support::Coverage::Fn(&Expected, &Actual, "HandlerRegistry rows")
		.expect("every HandlerRegistry row is referenced by a manifest entry");
}

use bbtree::unsync::BBTreeSet;
use Common::Transport::Manifest::Entry::Kind;
use ::DeriveTransport::{Transport, Transport::Policy};
