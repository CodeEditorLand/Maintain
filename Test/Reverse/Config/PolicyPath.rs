//! # Test::Reverse::Config::PolicyPath: The policy path relative to the Land root.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{Codegen::Generator::Reverse as ReverseCodegen, Derive::Reverse};

/// The policy path relative to the Land root.
pub(crate) const Const:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";
