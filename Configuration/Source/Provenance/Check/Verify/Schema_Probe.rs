//! # Provenance::Check::Verify::Schema_Probe: minimal typed header read of a non-canonical certificate
//!
//! ## Contract
//!
//! - `Struct`: the `Schema` and `Version` header fields of a legacy domain
//!   certificate, read when a declared certificate is not a canonical
//!   `Land.Certificate/1` document; a mismatch against the ledger row schema is
//!   reported as `CertificateSchema` instead of a generic parse error.
//!
//! ## Limits
//!
//! - Header probe only; full certificate parsing stays with
//!   `Hosted::Certificate::Parse`.

/// Minimal typed header read when a declared certificate is not a canonical
/// `Land.Certificate/1` document: a legacy domain certificate still declares
/// its own schema or version, and a mismatch against the ledger row schema is
/// reported as `CertificateSchema` instead of a generic parse error.
#[derive(serde::Deserialize)]
pub(super) struct Struct {
	#[serde(default)]
	pub(super) Schema: String,

	#[serde(default)]
	pub(super) Version: String,
}
