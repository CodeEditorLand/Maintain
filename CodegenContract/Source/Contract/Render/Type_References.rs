//! # Contract::Render::Type_References: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Type_References` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Type: &Type_Def) -> BBTreeSet<String> {
	let mut Refs: BBTreeSet<String> = BBTreeSet::new();

	for Field in &Type.Fields {
		Type_Expr_References(&Field.Type, &mut Refs);
	}

	for Item in &Type.Items {
		Type_Expr_References(&Item.Type, &mut Refs);
	}

	Refs
}


use super::Type_Expr_References::Fn as Type_Expr_References;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
