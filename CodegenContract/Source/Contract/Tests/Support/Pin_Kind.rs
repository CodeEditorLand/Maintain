//! # Contract::Tests::Support::Pin_Kind: one authoritative pin row

/// One authoritative pin row.
pub(crate) fn Fn(Kind: &str, File: &str, Name: &str, Anchor: &str) -> Pin {
	Pin {
		Kind: Kind.to_string(),

		File: File.to_string(),

		Name: Name.to_string(),

		Anchor: Anchor.to_string(),
	}
}

use crate::Contract::Model::Pin;
