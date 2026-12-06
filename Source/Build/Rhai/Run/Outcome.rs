//! # Build::Rhai::Run::Outcome: what a script produced
//!
//! ## What this is
//!
//! The environment variables, feature flags, workbench recommendation,
//! continuation flag and post-build output a profile's script produced, plus
//! whether it succeeded and why it did not.
//!
//! ## Why it exists
//!
//! A script failure is data, not an exception: the build reads
//! `PreBuildContinue` to decide whether to proceed. One struct means every
//! field has a name and a caller cannot read one the runner did not set.
//!
//! ## What it refuses
//!
//! - A panic on a script error: the error is a value.
//! - A missing flag: an absent script function keeps its default.
//! - A second shape: `Run::Fn` is the only producer.

use std::collections::HashMap;

/// What one profile's script produced.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The environment variables the script generated.
	pub EnvironmentVariables:HashMap<String, String>,

	/// Whether the script executed successfully.
	pub Success:bool,

	/// The error message, when execution failed.
	pub Error:Option<String>,

	/// Whether the build should continue with its pre-build steps.
	pub PreBuildContinue:bool,

	/// The output of the script's post-build steps.
	pub PostBuildOutput:Option<String>,

	/// The feature flags the script generated.
	pub Features:HashMap<String, bool>,

	/// The workbench type the script recommends.
	pub Workbench:Option<String>,
}
