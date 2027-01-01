//! # Test::Codegen::TransportManifest::Support::Model: The derived model, once per test.

/// The derived model, once per test.
pub(crate) fn Fn() -> Project::Model::ProjectModelRow {

	static MODEL:OnceLock<Project::Model::ProjectModelRow> = OnceLock::new();

	MODEL
		.get_or_init(|| {
			Transport::Fn::Fn(&crate::Support::Root::Fn())
				.expect("transport manifest derives")
		})
		.clone()
}

use std::sync::OnceLock;

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::{
	Transport,
	Transport::Project,
};
