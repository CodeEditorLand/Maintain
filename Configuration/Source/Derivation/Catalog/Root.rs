//! # Derivation::Catalog::Root: repository root convenience value
//!
//! ## Contract
//!
//! - `Fn(Path: &Path) -> PathBuf`: returns the same path as an owned `PathBuf` for callers that hold a repository path.
//!
//! ## Limits
//!
//! - Convenience copy only.

/// Convenience root type for a caller that holds a repository path.
pub fn Fn(Path: &Path) -> PathBuf { Path.to_path_buf() }

use std::path::{Path, PathBuf};
