//! # Contract::Render::Render_Ts_Type: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Type` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Out: &mut String, Type: &Type_Def) {
	if !Type.Doc.is_empty() {
		Line(Out, &format!("/** {} */", Type.Doc));
	}

	if Type.Kind == "struct" {
		Render_Ts_Struct(Out, Type);
	} else if Type.Kind == "tuple" {
		Render_Ts_Tuple(Out, Type);
	}
}


use super::Line::Fn as Line;
use super::Render_Ts_Struct::Fn as Render_Ts_Struct;
use super::Render_Ts_Tuple::Fn as Render_Ts_Tuple;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
