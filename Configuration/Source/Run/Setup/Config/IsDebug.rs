//! # Run::Setup::Config::IsDebug: whether the resolved environment marks a debug run

impl Struct {

	/// Whether the resolved environment marks this run as a debug run.
	pub fn IsDebug(&self) -> bool {
		self.EnvironmentVariables
			.get(DebugEnvironmentVariable)
			.map(|Value| Value == "true")
			.unwrap_or(false)
	}
}

use super::Struct;

use crate::Run::Values::Fallback::Switch::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;
