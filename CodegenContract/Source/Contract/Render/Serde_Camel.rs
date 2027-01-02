//! # Contract::Render::Serde_Camel: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Serde_Camel` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// serde's `rename_all = "camelCase"` applied to a snake_case Rust field.
pub(super) fn Fn(Field: &str) -> String {
	let mut Out = String::new();

	let mut Upper = false;

	for (Index, Char) in Field.chars().enumerate() {
		if Char == '_' {
			Upper = true;
		} else if Upper {
			Out.push(Char.to_ascii_uppercase());

			Upper = false;
		} else if Index == 0 {
			Out.push(Char.to_ascii_lowercase());
		} else {
			Out.push(Char);
		}
	}

	Out
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
