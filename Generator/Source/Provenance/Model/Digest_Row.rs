//! # Provenance::Model::Digest_Row: the canonical `Hosted::Certificate::DigestRow` alias
//!
//! ## Contract
//!
//! - `ModelDigest_RowRow` is a type alias of `Hosted::Certificate::DigestRow`;
//!   the provenance manifest and every canonical `Land.Certificate/1`
//!   certificate share one digest-row shape (`Path`, `Kind`, `SHA256`, `Bytes`,
//!   `Policy`).
//!
//! ## Limits
//!
//! - Shape only; `Provenance::Digest` computes the values.

/// One recorded input or output digest, identical to the canonical certificate
/// row.
pub type ModelDigest_RowRow = Hosted::Certificate::DigestRow;
