//! # Repository::Depth: how deep a repository sits
//!
//! ## What this is
//!
//! The one measure the tree passes order by: a work tree's path depth,
//! counted in components.
//!
//! ## Why it exists
//!
//! `Pin` and `Transport` both run bottom-up, and both need the same answer
//! to "which repository is deeper". One definition means the two orders
//! cannot drift.
//!
//! ## What it refuses
//!
//! - A second traversal: the caller already holds the path.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::Path;

/// How deep `At` sits, counted in path components.
pub fn Fn(At:&Path) -> usize { At.components().count() }
