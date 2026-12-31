//! # DocumentationCore::Tree: the target directory every render writes into
//!
//! ## What this is
//!
//! The one relative path - `Documentation/Rust` - that names a rustdoc target
//! directory below the directory cargo runs in.
//!
//! ## Why it exists
//!
//! The path appears on the argv of every render and in the report of every
//! verify, and the submodule working tree it names is the same file on disk as
//! the published repository. Spelling it once means a render cannot write to
//! `Target/doc` while a report reads `Documentation/Rust/doc`.
//!
//! ## What it refuses
//!
//! - An absolute path: the value resolves against the directory cargo runs in,
//!   so one constant serves an Element and the workspace.
//! - A second spelling: this constant is the only one.

/// The rustdoc target directory, relative to the directory cargo runs in.
pub const Path: &str = "Documentation/Rust";
