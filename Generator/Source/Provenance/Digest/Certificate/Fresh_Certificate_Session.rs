//! # Provenance::Digest::Certificate::Fresh_Certificate_Session: freshness verification over one shared digest session

/// `Certificate::Fresh_Certificate_With::Fn` over one shared digest session: rows the session
/// resolves (files, directories, non-empty globs, derived sections and the
/// KnowledgeDCE composite globs) are served from its memo; every other row
/// falls through to `Hosted::Certificate::Fresh_With`'s canonical verifier,
/// preserving exact problem codes and details.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Session: &Session<'_>,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh_With(Certificate, Root, |Row, _| {
		Session.Certificate_Row(Certificate, Row)
	})
}

use crate::Provenance::Digest::Session::Struct as Session;
use std::path::Path;
