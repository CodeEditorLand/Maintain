//! # Test::Reverse::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

use std::path::{Path, PathBuf};

use ::CodegenGenerator::Generator::Reverse as ReverseCodegen;
use DeriveReverse::Reverse;
