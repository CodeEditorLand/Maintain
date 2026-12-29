//! # Test::Codegen::ServicesManifest::Support::Load: Resolve the Land root and load the typed manifest.

/// Resolve the Land root and load the typed manifest.
pub(crate) fn Fn() -> (std::path::PathBuf, Services::Record::Manifest::Struct) {
	(Root::Fn::Fn().expect("land root"), Services::Record::Manifest::Fn())
}

use std::collections::BTreeSet;

use ::Codegen::Generator::Services;
use ::Runtime::Root;
use LibraryMaintain::{Gate};
