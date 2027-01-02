//! # Manual::Render::Environment_Table: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Environment_Table` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(
	Environment: &BBTreeMap<String, String>,

	Keys: &[String],
) -> Vec<String> {
	if Keys.is_empty() {
		return vec![
			String::from("No matching keys in the resolved environment."),
			String::new(),
		];
	}

	let mut Rows: Vec<Vec<String>> = Vec::new();

	for Key in Keys {
		Rows.push(vec![
			Code(Key),
			Code_Or_Dash(
				Environment.get(Key).map(String::as_str).unwrap_or(""),
			),
		]);
	}

	Table(&["Key", "Value"], Rows)
}

use bbtree::unsync::BBTreeMap;

use super::Table::Fn as Table;
use super::Code::Fn as Code;
use super::Code_Or_Dash::Fn as Code_Or_Dash;
