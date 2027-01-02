//! # Contract::Render::Ts_Type: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Type` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Type: &Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("string"),

				"number" => String::from("number"),

				"boolean" => String::from("boolean"),

				_ => String::from("JSONValue"),
			}
		},

		Type_Expr::Ref { Ref } => Ref.clone(),

		Type_Expr::Array { Array } => {
			let Inner = Ts_Type(Array);

			if Inner.contains('|') || Inner.contains('&') {
				format!("({Inner})[]")
			} else {
				format!("{Inner}[]")
			}
		},
	}
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
