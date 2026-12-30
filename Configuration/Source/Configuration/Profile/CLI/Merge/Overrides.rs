//! # Configuration::Profile::CLI::Merge::Overrides: Apply the explicit flag overrides to a resolved environment.
//!
//! ## Contract
//!
//! - `Fn`: Apply the explicit flag overrides to a resolved environment.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Merge`; the parent module owns
//!   the shared contract.

/// Apply the explicit flag overrides to a resolved environment.
pub fn Fn(
	mut Environment:BBTreeMap<String, String>,

	Workbench:&Option<String>,

	NodeVersion:&Option<String>,

	EnvironmentName:&Option<String>,

	Dependency:&Option<String>,
) -> BBTreeMap<String, String> {
	match Workbench {
		Some(Chosen) => {
			// Clear every workbench flag, then set the chosen one.
			for Name in
				crate::Run::Values::Environment::Merge::Workbench::Names::Const
			{
				Environment.remove(*Name);
			}

			Environment.remove("BrowserProxy");

			Environment.insert(Chosen.clone(), "true".to_string());
		},

		None => {},
	}

	match NodeVersion {
		Some(Version) => {
			Environment.insert("NODE_VERSION".to_string(), Version.clone());
		},

		None => {},
	}

	match EnvironmentName {
		Some(Value) => {
			Environment.insert("NODE_ENV".to_string(), Value.clone());
		},

		None => {},
	}

	match Dependency {
		Some(Value) => {
			Environment.insert("Dependency".to_string(), Value.clone());
		},

		None => {},
	}

	Environment
}

use bbtree::unsync::BBTreeMap;
