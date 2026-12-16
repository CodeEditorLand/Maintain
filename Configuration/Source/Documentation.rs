//! # Documentation: the rustdoc trees of the Elements
//!
//! ## What this is
//!
//! The context that regenerates one rustdoc tree per Rust Element and one
//! aggregate tree for the workspace, and the read-only pass that says whether
//! a tree is current.
//!
//! ## Why it exists
//!
//! Each Element publishes its own `Documentation/Rust` repository, and the
//! workspace publishes the aggregate. Until now that was a shell loop: one
//! `cargo doc` per crate, a target directory named on each, and a
//! hand-maintained `_headers` file the build deletes. A loop leaves no verb
//! for the next session to re-run, no plan to review, and no record of which
//! tree failed.
//!
//! ## What it refuses
//!
//! - A second walk: the Elements are one directory listing, and the aggregate
//!   is one path.
//! - A private target directory: `--target-dir` is on the argv, so a crate's
//!   own `Target` setting is never silently used.
//! - A toolchain of its own: the active nightly is what the tree pins, and
//!   `Verify` reads it rather than choosing one.
//!
//! Schema index: `Documentation` declares the documentation context.

pub mod Header;

pub mod Policy;

pub mod Render;

pub mod Run;

pub mod Scope;

pub mod Tree;

pub mod Verb;

pub mod Verify;
