//! # Test::Codegen::TransportManifest::Support::Handlers: The derived HandlerRegistry rows.

/// The derived HandlerRegistry rows.
pub(crate) fn Fn() -> Vec<Extract::Record::Handler::RecordHandlerRow> {

	Extract::Entry::Handlers::Fn(&crate::Support::Root::Fn())
		.expect("handler rows")
}

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::{
	Transport,
	Transport::Extract,
};
