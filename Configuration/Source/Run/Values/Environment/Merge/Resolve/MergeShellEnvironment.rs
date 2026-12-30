//! # Run::Values::Environment::Merge::Resolve::MergeShellEnvironment: the second layer

/// Merge the shell variables the build system owns, the second layer.
pub(crate) fn Fn(Environment:&mut BBTreeMap<String, String>) {
	for Variable in super::ShellVariables::Const
		.iter()
		.copied()
		.chain(Common::Environment::Keys::Build::Const.iter().copied())
		.chain(super::super::Workbench::Names::Const.iter().copied())
	{
		match Hosted::Environment::Read::String(Variable) {
			Some(Value) => {
				Environment.insert(Variable.to_string(), Value);
			},

			None => {},
		}
	}
}

use bbtree::unsync::BBTreeMap;
