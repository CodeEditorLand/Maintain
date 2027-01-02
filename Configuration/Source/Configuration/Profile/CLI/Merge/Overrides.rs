//! # Configuration::Profile::CLI::Merge::Overrides: Apply the explicit flag overrides to a resolved environment.
//!
//! ## Contract
//!
//! - `Fn`: Apply the explicit flag overrides to a resolved environment through
//!   the one `Merge::Flags::Apply_Overrides` owner (workbench flags and
//!   BrowserProxy cleared before setting the chosen workbench; NODE_VERSION,
//!   NODE_ENV and Dependency overrides).
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Merge`; the parent module owns
//!   the shared contract.

/// Apply the explicit flag overrides to a resolved environment.
pub fn Fn(
	Environment: BBTreeMap<String, String>,

	Workbench: &Option<String>,

	NodeVersion: &Option<String>,

	EnvironmentName: &Option<String>,

	Dependency: &Option<String>,
) -> BBTreeMap<String, String> {
	crate::Configuration::Profile::CLI::Merge::Flags::Apply_Overrides(
		Environment,
		Workbench,
		NodeVersion,
		EnvironmentName,
		Dependency,
	)
}

use bbtree::unsync::BBTreeMap;
