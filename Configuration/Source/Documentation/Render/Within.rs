//! # Documentation::Render::Within: How many trees one render builds at once.
//!
//! ## Contract
//!
//! - `Const`: one tree at a time: every tree render is a full `cargo doc`
//!   dependency build, so concurrent trees would compete for the shared Cargo
//!   target directory and memory. Documentation rendering is a single Cargo
//!   tree sequence, never competing Cargo trees.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// How many trees one render builds at once.
///
/// One: each `cargo doc` is a full dependency build in its own target
/// directory, so parallel trees would compete for memory and the build
/// machine; the render stays a sequential Cargo sequence.
pub const Const:usize = 1;
