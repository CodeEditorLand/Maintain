//! # Build::Package::Tests::Support::Scratch::Write_File: write one fixture file under a base directory

/// Write one fixture file under a base directory through the shared
/// `TestSupport::Scratch::Write_Bytes` owner.
pub(crate) fn Fn(Base: &Path, Relative: &str, Bytes: &[u8]) {
	TestSupport::Scratch::Write_Bytes::Fn(Base, Relative, Bytes);
}

use std::path::Path;
