//! # Documentation::Scope::Covers: Whether one directory carries both paths a render needs.
//!
//! ## Contract
//!
//! - `Resolve::Fn`: Whether one directory carries both paths a render needs.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Scope`; the parent module owns the shared
//!   contract.

/// Whether one directory carries both paths a render needs.
pub fn Fn(Directory:&Path) -> bool {
	Directory.join("Cargo.toml").is_file()
		&& Directory.join(Tree::Path).is_dir()
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Documentation::Tree;
