//! # Provenance::Digest::Certificate: certificate freshness verification and digest-row resolution
//!
//! ## Contract
//!
//! - `Derived_Resolver::Struct` is the thin Store::Derived adapter implementing
//!   `Hosted::Certificate::Resolver` (optional derived read snapshot,
//!   KnowledgeDCE composite globs, section resolver through `Section::Digest`);
//!   `Derived_Resolver::Owned` is its owning single-certificate view.
//! - `Fresh_Certificate::Fn`, `Fresh_Certificate_With::Fn` and
//!   `Fresh_Certificate_Session::Fn` verify certificate freshness through
//!   `Hosted::Certificate::Fresh::Fn`/`Fresh::With`/`Fresh::With_Session`.
//! - `Resolve_Certificate_Row::Fn` and `Resolve_Certificate_Row_With::Fn` are
//!   thin resolver views over `Derived_Resolver` for non-canonical certificate
//!   rows; `Certificate_Uses_Derived::Fn` reports whether a certificate names a
//!   derived section path.
//!
//! ## Limits
//!
//! - Every other row falls through to the canonical `Hosted::Digest::Tree`
//!   verifier; no digest or section codec is implemented here.

pub mod Derived_Resolver;

pub mod Certificate_Uses_Derived;

pub mod Fresh_Certificate;

pub mod Fresh_Certificate_Session;

pub mod Fresh_Certificate_With;

pub mod Resolve_Certificate_Row;

pub mod Resolve_Certificate_Row_With;
