//! # Run::Setup::Config::Selected: the workbench the explicit flag names

use super::Struct;

impl Struct {
	/// The workbench the explicit flag names, or the first one enabled.
	pub fn Selected(&self) -> Option<String> {
		match self.Workbench.clone() {
			Some(Chosen) => {
				return Some(Chosen);
			},

			None => {},
		}

		for Name in crate::Run::Values::Environment::Merge::Workbench::Names::Const {
			match self
				.EnvironmentVariables
				.get(*Name)
				.map(|Value| Value == "true")
				.unwrap_or(false)
			{
				true => {
					return Some((*Name).to_string());
				},

				false => {},
			}
		}

		None
	}
}
