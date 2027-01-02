//! # Provenance::Digest::Certificate::Fresh_Certificate_Session: freshness verification over one shared digest session

/// `Hosted::Certificate::Fresh::With_Session` over one shared digest session:
/// rows the session resolves (files, directories, non-empty globs, derived
/// sections and the KnowledgeDCE composite globs) are served from its memo;
/// every other row falls through to the canonical verifier, preserving exact
/// problem codes and details.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Session: &Session<'_>,
) -> Vec<Hosted::Certificate::Problem> {
	Session.Fresh_With_Session(Certificate, Root)
}

use crate::Provenance::Digest::Session::Struct as Session;
use std::path::Path;
