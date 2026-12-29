//! # Test::Codegen::ServicesManifest::Support::Load: Resolve the Land root and load the typed manifest.

/// Resolve the Land root and load the typed manifest.
pub(crate) fn Fn() -> (std::path::PathBuf, Services::Record::Manifest::Struct) {
	let Root = Root::Fn::Fn().expect("land root");

	let Manifest = Services::Record::Manifest::Fn();

	(Root, Manifest)
}

use std::collections::BTreeSet;

use LibraryMaintain::{Codegen::Generator::Services, Gate, Runtime::Root};
