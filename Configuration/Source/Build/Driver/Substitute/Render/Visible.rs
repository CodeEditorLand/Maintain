//! # Build::Driver::Substitute::Render::Visible: whether a schema member belongs on the public service contract: private, protected and `declare` members and constructors are left out

/// Whether a schema member belongs on the public service contract: private,
/// protected and `declare` members and constructors are left out.
pub(crate) fn Fn(Member: &Store::Contract::Schema::Member) -> bool {
	let Signature = Member.Signature.trim_start();

	if Signature.starts_with("private ")
		|| Signature.starts_with("protected ")
		|| Signature.starts_with("declare ")
	{
		return false;
	}

	!matches!(
		Member.Name.as_str(),
		"private" | "protected" | "declare" | "constructor"
	)
}

use crate::Build::Driver::Substitute::Hook::Contract::Fn as Contract;
use self::Fn as Visible;
