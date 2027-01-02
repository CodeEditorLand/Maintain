//! # Provenance::Digest::Session::Certificate: memoized certificate row digests, states and section Merkle roots
//!
//! ## Contract
//!
//! - `Certificate_Row::Fn` is a thin view over
//!   `Hosted::Certificate::Session::Struct::Certificate_Row` (memoized owning
//!   resolver for one certificate row).
//! - `Certificate_Row_State::Fn` and `Certificate_Section_Root::Fn` are thin
//!   views over `Hosted::Certificate::Session. Struct::{Certificate_Row_State,
//!   Section_Rows}` with the Maintain `Error_Digest::Certificate_Error`
//!   convention and the Maintain `Merkle::Root` fold.
//!
//! ## Limits
//!
//! - `None` falls through to the canonical `Hosted::Certificate` verifier; the
//!   KnowledgeDCE composite-glob policy lives in `Derived_Resolver`.

pub mod Certificate_Row;

pub mod Certificate_Row_State;

pub mod Certificate_Section_Root;
