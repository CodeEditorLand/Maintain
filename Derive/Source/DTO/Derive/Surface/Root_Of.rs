//! # Derive::DTO::Derive::Surface::Root_Of: The repository root of one source path.
//!
//! ## Contract
//!
//! - `Fn`: The repository root of one source path.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the
//!   shared contract.

/// The repository root of one source path.
pub fn Fn(Path:&Path) -> PathBuf { Path.to_path_buf() }

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
