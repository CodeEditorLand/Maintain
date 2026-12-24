//! # Format::Rule::Keys::Exclude: The directory names this pass never rewrites, at any depth.
//!
//! ## Contract
//!
//! - `Const`: The directory names this pass never rewrites, at any depth.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared contract.

/// The directory names this pass never rewrites, at any depth.
pub const Const:[&str; 15] = [
