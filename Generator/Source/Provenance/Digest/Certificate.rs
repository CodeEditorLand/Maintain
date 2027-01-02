//! # Provenance::Digest::Certificate: certificate freshness verification and digest-row resolution
//!
//! ## Contract
//!
//! - `Fresh_Certificate::Fn`, `Fresh_Certificate_With::Fn` and `Fresh_Certificate_Session::Fn` verify certificate freshness.
//! - `Resolve_Certificate_Row::Fn` and `Resolve_Certificate_Row_With::Fn` resolve non-canonical certificate rows through the owning generator's digest conventions.
//! - `Certificate_Digests::Fn`, `Certificate_Uses_Derived::Fn` and `Resolve_Certificate_Digest::Fn` are the shared resolver helpers.
//!
//! ## Limits
//!
//! - Every other row falls through to the canonical `Hosted::Digest::Tree` verifier.

pub mod Certificate_Digests;

pub mod Certificate_Uses_Derived;

pub mod Fresh_Certificate;

pub mod Fresh_Certificate_Session;

pub mod Fresh_Certificate_With;

pub mod Resolve_Certificate_Digest;

pub mod Resolve_Certificate_Row;

pub mod Resolve_Certificate_Row_With;
