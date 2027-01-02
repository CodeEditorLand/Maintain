//! # Build::Pipeline::Digest::Gate_Row_Inputs_Digest: digest one gate row's
//! declared inputs for a stage

pub(crate) fn Fn(
	Root: &Path,

	Name: &str,

	Fallback: &[&str],
) -> String {
	if let Some(Row) = crate::Registry::Derivation::Gates::Fn()
		.iter()
		.find(|Each| Each.Name == Name)
	{
		let Declared: Vec<&str> =
			Row.Inputs.iter().map(|Each| Each.Value).collect();

		if !Declared.is_empty() {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root, &Declared,
			);
		}
	}

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, Fallback)
}

use std::path::Path;
