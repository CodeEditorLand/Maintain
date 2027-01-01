//! # Test::Codegen::TransportManifest::Support::ChannelServer: The ChannelServer pairs.

/// The ChannelServer pairs.
pub(crate) fn Fn() -> Vec<(String, String)> {

	Extract::Entry::ChannelServer::Fn(&crate::Support::Root::Fn())
		.expect("channel server pairs")
}

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::{
	Transport,
	Transport::Extract,
};
