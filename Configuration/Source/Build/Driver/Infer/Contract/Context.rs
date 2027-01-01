//! # Build::Driver::Infer::Contract::Context: What one inference hook is handed.

/// What one inference hook is handed.
pub struct ContractContextRowType {
	/// The profile name the plan was derived for.
	pub Profile: String,

	/// The knowledge store path.
	pub Knowledge: PathBuf,

	/// The Land root.
	pub Root: PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest: String,

	/// The profile environment pairs passed to child processes.
	pub Environment: Vec<(String, String)>,
}

use std::path::PathBuf;

use self::ContractContextRowType as Context;
