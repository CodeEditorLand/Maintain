//! # Test::Codegen::ServicesManifest::Support::Load: Resolve the Land root and read the authored manifest.

/// Resolve the Land root and read the authored manifest.
pub(crate) fn Fn() -> (std::path::PathBuf, Services::Record::Manifest::Struct) {

	let Root = Root::Fn::Fn().expect("land root");

	let Manifest = Services::Read::Fn(&Root).expect("services manifest");

	(Root, Manifest)
}

use std::collections::BTreeSet;

use LibraryMaintain::{Codegen::Generator::Services, Gate, Runtime::Root};
