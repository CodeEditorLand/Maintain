//! # Test::Provenance::Support::Ledger::Assert_Table_Selector_Changes: assert one store table selector digest and declared-input digest change after a mutation.

/// Prove one store selector resolves to a real table digest and that
/// changing its underlying typed table changes both the input row digest and
/// the declared-inputs stage digest.
pub(crate) fn Fn(
	Root: &Path,

	Name: &str,

	Mutate: impl FnOnce(),
) {
	let Selector = format!("Target/Knowledge.redb#{Name}");

	let Before_Row = ::Generator::Provenance::Digest::Declared::Input::Fn(Root, &Selector);

	assert_eq!(Before_Row.Kind, "File", "{Name} resolves to its typed table");

	assert_eq!(Before_Row.SHA256.len(), 64, "{Name} has a real table digest");

	let Before = ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
		Root,
		&[Selector.as_str()],
	);

	Mutate();

	let After_Row = ::Generator::Provenance::Digest::Declared::Input::Fn(Root, &Selector);

	assert_eq!(After_Row.Kind, "File", "{Name} still resolves after change");

	assert_ne!(
		Before_Row.SHA256, After_Row.SHA256,
		"{Name} table digest changes when its rows change"
	);

	let After = ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
		Root,
		&[Selector.as_str()],
	);

	assert_ne!(
		Before, After,
		"Declared::Inputs_Digest::Fn changes when the {Name} table changes"
	);
}

use std::path::Path;
