//! # Contract::Render::Ts_Type_Spec: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Type_Spec` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Compact field type descriptor: `0` string, `1` number, `2` boolean,
/// `3` JSON, `() => <Ref>Codec` or `[<Inner>]`.
pub(super) fn Fn(Type: &Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("0"),

				"number" => String::from("1"),

				"boolean" => String::from("2"),

				_ => String::from("3"),
			}
		},

		Type_Expr::Ref { Ref } => format!("() => {Ref}Codec"),

		Type_Expr::Array { Array } => {
			format!("[{}]", Ts_Type_Spec(Array))
		},
	}
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
