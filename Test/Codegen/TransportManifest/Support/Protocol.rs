//! # Test::Codegen::TransportManifest::Support::Protocol: The derived protocol tables.

/// The derived protocol tables.
pub(crate) fn Fn() -> Extract::Record::Protocol::RecordProtocol {

	Extract::Entry::Protocol::Fn(&crate::Support::Root::Fn())
		.expect("derived protocol rows")
}

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::{
	Transport,
	Transport::Extract,
};
