//! # Manual::Render::Code_Or_Dash: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Code_Or_Dash` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Value: &str) -> String {
	match Value.is_empty() {
		true => String::from("-"),

		false => Code(Value),
	}
}


use super::Code::Fn as Code;
