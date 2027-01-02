//! # Contract::Render::Upper_Snake: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Upper_Snake` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Name: &str) -> String {
	let Chars: Vec<char> = Name.chars().collect();

	let mut Out = String::new();

	for (Index, Char) in Chars.iter().enumerate() {
		if Index > 0 && Char.is_ascii_uppercase() {
			let Previous = Chars[Index - 1];

			if Previous.is_ascii_lowercase() || Previous.is_ascii_digit() {
				Out.push('_');
			}
		}

		Out.push(Char.to_ascii_uppercase());
	}

	Out
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
