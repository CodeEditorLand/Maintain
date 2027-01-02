//! # Provenance::Digest::Configuration::Configuration_Digest: SHA-256 of the process configuration relevant to stage outputs

/// SHA-256 of the process configuration relevant to stage outputs: the sorted
/// `LAND_*` and `LandBuild*` environment variables plus the caller's explicit
/// `(name, value)` configuration pairs.
///
/// Cache location, cache gate and cache tuning variables (`Configuration::Cache_Location::Fn`)
/// are excluded: they select where cached artifacts live or how much is kept,
/// never the bytes a stage produces, so worktrees and agents that share one
/// cache with different cache paths or limits still compute the same stage
/// identity.
///
/// Only a digest is recorded; no environment value is stored or printed.
pub fn Fn(Configuration: &[(&str, &str)]) -> String {
	let mut Parts: Vec<String> = Configuration
		.iter()
		.map(|(Name, Value)| format!("{Name}={Value}"))
		.collect();

	let mut Environment: Vec<(String, String)> =
		Hosted::Environment::Read::Variables_OS()
			.into_iter()
			.filter_map(|(Name, Value)| {
				let Name = Name.to_string_lossy().into_owned();

				((Name.starts_with("LAND_") || Name.starts_with("LandBuild"))
					&& !Cache_Location(&Name))
				.then(|| (Name, Value.to_string_lossy().into_owned()))
			})
			.collect();

	Environment.sort();

	for (Name, Value) in Environment {
		Parts.push(format!("environment:{Name}={Value}"));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

use crate::Provenance::Digest::Configuration::Cache_Location::Fn as Cache_Location;
