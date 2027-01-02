//! # Contract::Render::Contract_Names: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Contract_Names` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Distinct contract families in schema order of first occurrence.
pub fn Fn(Types: &[Type_Def]) -> Vec<String> {
	let mut Names: Vec<String> = Vec::new();

	for Type in Types {
		if !Names.contains(&Type.Contract) {
			Names.push(Type.Contract.clone());
		}
	}

	Names
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
