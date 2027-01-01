//! # Configuration::Workbench::Default: the workbench a profile builds
//!
//! ## Contract
//!
//! - `Fn(Configuration, Name) -> String`: the profile's `Workbench`, else
//!   `Workbench.Default`, else `"Browser"`.
//! - `MUST NOT` return an empty string: the last resort is `"Browser"`
//!   (mechanism: the final literal return).
//!
//! ## Limits
//!
//! - Does not check the result against `Workbench.Available`.
//! - Does not infer a workbench from the profile name: only the declared fields
//!   are read.

/// The workbench type a profile builds.
pub fn Fn(
	Configuration: &crate::Configuration::MaintainConfigurationRow,

	Name: &str,
) -> String {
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
