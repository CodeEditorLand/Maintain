//! # Configuration::Workbench::Default: the workbench a profile builds
//!
//! ## What this is
//!
//! The workbench type a profile names, or the file's default, or `Browser`.
//!
//! ## Why it exists
//!
//! Three readers need the same answer - the environment resolver, the
//! feature resolver and the profile validator - so the fallback order is
//! decided once.
//!
//! ## What it refuses
//!
//! - An empty answer: the last resort is `Browser`, never an empty string.
//! - A guess from the profile name: only the declared fields are read.
//! - A second default: the file's `workbench.default` is the one default.

/// The workbench type a profile builds.
pub fn Fn(Configuration:&crate::Configuration::Struct, Name:&str) -> String {
	match Configuration.Profiles.get(Name) {
		Some(Found) => {
			match &Found.Workbench {
				Some(Choice) => return Choice.clone(),

				None => {},
			}
		},

		None => {},
	}

	match &Configuration.Workbench {
		Some(Block) => {
			match &Block.Default {
				Some(Declared) => return Declared.clone(),

				None => {},
			}
		},

		None => {},
	}

	"Browser".to_string()
}
