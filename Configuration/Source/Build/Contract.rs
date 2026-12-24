//! # Build::Contract: the build transaction's data and vocabulary
//!
//! ## Contract
//!
//! - Declares the argument set, the decision row, the bundle environment, the
//!   failure enum, the fact reader, the fallback literals, the manifest and the
//!   target platform.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Argument;

pub mod Decision;

pub mod Environment;

pub mod Error;

pub mod Fact;

pub mod Fallback;

pub mod Manifest;

pub mod Target;
