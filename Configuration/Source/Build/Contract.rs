//! # Build::Contract: the build transaction's data and vocabulary
//!
//! ## Contract
//!
//! - Declares the decision row; the argument set, failure enum, bundle
//!   environment, fallback literals, manifest and target platform live in the
//!   `BuildArgument`, `BuildError`, `BuildEnvironment`, `BuildFallback`,
//!   `BuildManifest` and `BuildTarget` leaf crates.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Decision;
