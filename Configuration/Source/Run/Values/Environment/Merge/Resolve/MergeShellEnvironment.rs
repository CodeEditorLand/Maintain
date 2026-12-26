//! # Run::Values::Environment::Merge::Resolve::MergeShellEnvironment: the second layer

/// Merge the shell variables the build system owns, the second layer.
pub(crate) fn Fn(Environment:&mut HashMap<String, String>) {

	for Variable in super::ShellVariables::Const
		.iter()
		.copied()
		.chain(Common::Environment::Keys::Build::Const.iter().copied())
		.chain(super::super::Workbench::Names::Const.iter().copied())

	{
		match std::env::var(Variable) {
			Ok(Value) => {
				Environment.insert(Variable.to_string(), Value);
			},

			Err(_Cause) => {},
		}
	}
}

use std::collections::HashMap;
