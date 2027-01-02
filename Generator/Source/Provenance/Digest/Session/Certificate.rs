//! # Provenance::Digest::Session::Certificate: memoized certificate row digests, states and section Merkle roots
//!
//! ## Contract
//!
//! - `Certificate_Row::Fn` memoizes one certificate digest-row resolution; `Compute_Certificate_Row::Fn` resolves it.
//! - `Certificate_Row_State::Fn` and `Certificate_Section_Root::Fn` project current/missing/unreadable state and the section Merkle root.
//! - `Knowledge_DCE_Digests::Fn` and `Certificate_Uses_Knowledge_DCE::Fn` own the KnowledgeDCE composite-glob path.
//!
//! ## Limits
//!
//! - `None` falls through to the canonical `Hosted::Certificate` verifier.

pub mod Certificate_Row;

pub mod Certificate_Row_State;

pub mod Certificate_Section_Root;

pub mod Certificate_Uses_Knowledge_DCE;

pub mod Compute_Certificate_Row;

pub mod Knowledge_DCE_Digests;
