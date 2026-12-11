//! # Repository::Setting::API: build and run one `gh api` call
//!
//! ## What this is
//!
//! The argument list one repository setting needs - method, JSON accept
//! header, API version, path, `--silent`, then one `-f key=value` per field
//! - handed to the shared `gh` seam.
//!
//! ## Why it exists
//!
//! The six settings are one call shape with different fields. Keeping the
//! shape here means `Setting` names only the calls, and the invocation
//! itself is the same one `Rename` and `Default` use.
//!
//! ## What it refuses
//!
//! - A shell: the arguments are a list.
//! - A second seam: the run is delegated to `GitHub::API`, so the program
//!   and stdin policy stay in one place.
//!
//! Implementation detail: `Fn` is the only function here.

/// Run one `gh api` call through the crate's command seam.
pub fn Fn(Path:&str, Each:&super::Call) -> Result<(), String> {
	let mut Args:Vec<String> = vec![
		"api".to_string(),
		"--method".to_string(),
		Each.Method.to_string(),
		"-H".to_string(),
		"Accept: application/vnd.github+json".to_string(),
		"-H".to_string(),
		super::Version.to_string(),
		Path.to_string(),
		"--silent".to_string(),
	];

	for (Key, Value) in Each.Fields {
		Args.push("-f".to_string());

		Args.push(format!("{}={}", Key, Value));
	}

	crate::Repository::GitHub::API::Fn(&Args)
}
