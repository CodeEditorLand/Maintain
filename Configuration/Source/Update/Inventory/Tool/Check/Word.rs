//! # Update::Inventory::Tool::Check::Word: Word

pub(crate) fn Fn(Present:bool) -> &'static str {

	match Present {
		true => "ok",

		false => "missing",
	}
}

use crate::Update::Inventory::Require::Kind;
