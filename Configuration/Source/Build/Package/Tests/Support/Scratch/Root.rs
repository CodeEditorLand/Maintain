//! # Build::Package::Tests::Support::Scratch::Root: resolve the Land repository root from the crate manifest directory

/// Resolve the Land repository root from the crate manifest directory.
pub(crate) fn Fn() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

use std::path::{Path, PathBuf};
