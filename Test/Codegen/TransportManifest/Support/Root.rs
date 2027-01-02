//! # Test::Codegen::TransportManifest::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {
	TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
}

use std::path::PathBuf;

use Common::Transport::Manifest::Entry::Kind;
use ::DeriveTransport::Transport;
