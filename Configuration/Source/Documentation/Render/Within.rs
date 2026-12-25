//! # Documentation::Render::Within: How many trees one render builds at once.
//!
//! ## Contract
//!
//! - `Const`: How many trees one render builds at once.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// How many trees one render builds at once.
///
/// Each `cargo doc` is a full dependency build in its own target directory and
/// starts several compiler processes of its own, so the bound is the machine's
/// cores divided by that fan-out rather than the core count itself.
pub const Const:usize = 4;
