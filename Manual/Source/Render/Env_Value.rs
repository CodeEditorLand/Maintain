//! # Manual::Render::Env_Value: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Env_Value` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Environment: &BBTreeMap<String, String>, Key: &str) -> String {
	match Environment.get(Key) {
		Some(Value) if !Value.is_empty() => Value.clone(),

		_ => String::from("-"),
	}
}

use bbtree::unsync::BBTreeMap;
