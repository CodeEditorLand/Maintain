//! # Contract::Render::Type_Expr_References: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Type_Expr_References` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Type: &Type_Expr, Refs: &mut BBTreeSet<String>) {
	match Type {
		Type_Expr::Primitive(_) => {},

		Type_Expr::Ref { Ref } => {
			Refs.insert(Ref.clone());
		},

		Type_Expr::Array { Array } => Type_Expr_References(Array, Refs),
	}
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
