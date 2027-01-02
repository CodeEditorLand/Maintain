//! # Provenance::Check::Test: context-digest unit test and its fixtures
//!
//! ## Contract
//!
//! - `Context_Digest_Tracks_Ledger_Certificate_And_Source_State`: asserts
//!   `Context_Digest` is stable while the ledger, source and certificate stay
//!   unchanged and changes when a certificate input row, the certificate
//!   content, a generator source or a ledger row changes.
//! - `Temp`, `Certificate` and `Ledger`: the temporary-root, certificate and
//!   ledger-view fixtures.
//!
//! ## Limits
//!
//! - Writes temporary scratch directories under the OS temp directory and
//!   removes them.

mod Certificate;

mod Context_Digest_Tracks_Ledger_Certificate_And_Source_State;

mod Ledger;

mod Temp;
