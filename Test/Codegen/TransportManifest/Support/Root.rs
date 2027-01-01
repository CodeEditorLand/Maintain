//! # Test::Codegen::TransportManifest::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

use std::path::PathBuf;

use Common::Transport::Manifest::Entry::Kind;

use ::DeriveTransport::Transport;
