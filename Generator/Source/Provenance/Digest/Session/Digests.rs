//! # Provenance::Digest::Session::Digests: memoized file, directory, glob and section digest primitives
//!
//! ## Contract
//!
//! - Each leaf memoizes one digest primitive in the session map and delegates to the owning tree/section digest function.
//!
//! ## Limits
//!
//! - Maps persist only for one session.

pub mod Directory_Digest;

pub mod File_Digest;

pub mod Glob_Digest;

pub mod Section_Digest;
