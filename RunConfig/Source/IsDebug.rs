//! # RunConfig::IsDebug: whether the resolved environment marks a debug run

impl RunConfiguration {

	/// Whether the resolved environment marks this run as a debug run.
	pub fn IsDebug(&self) -> bool {
		self.EnvironmentVariables
			.get(DebugEnvironmentVariable)
			.map(|Value| Value == "true")
			.unwrap_or(false)
	}
}

use ::RunFallback::Switch::DebugEnvironmentVariable::Const as DebugEnvironmentVariable;

use super::RunConfiguration;
