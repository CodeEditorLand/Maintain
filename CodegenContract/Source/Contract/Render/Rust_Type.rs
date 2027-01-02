//! # Contract::Render::Rust_Type: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Rust_Type` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Type: &Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("String"),

				"number" => String::from("f64"),

				"boolean" => String::from("bool"),

				_ => String::from("Value"),
			}
		},

		Type_Expr::Ref { Ref } => Ref.clone(),

		Type_Expr::Array { Array } => format!("Vec<{}>", Rust_Type(Array)),
	}
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
