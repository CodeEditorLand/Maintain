//! # Configuration::Profile::Kind: classify a profile name by build kind
//!
//! ## Contract
//!
//! - `Is_Production(<Name>) -> bool`: the lowercased name starts with
//!   `production` or `release`.
//! - `Is_Debug(<Name>) -> bool`: the lowercased name starts with `debug`.
//! - `Is_Release(<Name>, <NodeEnv>) -> bool`: production profile or
//!   `NODE_ENV=production`.
//!
//! ## Limits
//!
//! - Name prefixes only; does not inspect the profile's environment except for
//!   `Is_Release`'s explicit `NodeEnv` argument.

/// Whether a profile name is a production or release profile.
pub fn Is_Production(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	Lower.starts_with("production") || Lower.starts_with("release")
}

/// Whether a profile name is a debug profile.
pub fn Is_Debug(Name: &str) -> bool {
	Name.to_ascii_lowercase().starts_with("debug")
}

/// Whether a profile is a release build by name or by `NODE_ENV`.
pub fn Is_Release(Name: &str, NodeEnv: Option<&str>) -> bool {
	Is_Production(Name)
		|| NodeEnv
			== Some(crate::Configuration::Profile::CLI::Merge::Flags::Node_Environment_Production)
}
