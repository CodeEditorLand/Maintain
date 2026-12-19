//! # Documentation: the rustdoc trees of the Elements
//!
//! ## Contract
//!
//! - `Schema index`: declares `Header`, `Policy`, `Render`, `Run`, `Scope`,
//!   `Tree`, `Verb` and `Verify`.
//! - `MUST` build one rustdoc tree per Rust Element and one aggregate tree
//!   for the workspace (mechanism: `Scope` and `Render`).
//! - `MUST` pass `--target-dir` on the argv so a crate's own `Target` setting
//!   cannot redirect output (mechanism: `Render::Build` argument list).
//! - `MUST` compare a tree against the active nightly's rustdoc version and
//!   the current `_headers` policy, not choose a toolchain (mechanism:
//!   `Verify::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Render` owns the build, `Run`
//!   owns the verb and `Verify` owns the read-only check.
//!
//! Because: a shell loop left no verb to re-run, no plan to review and no
//! record of which tree failed.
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
