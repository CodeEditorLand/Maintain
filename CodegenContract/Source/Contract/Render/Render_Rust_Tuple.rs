//! # Contract::Render::Render_Rust_Tuple: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Rust_Tuple` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Out: &mut String, Type: &Type_Def) {
	Line(Out, &format!("pub struct {}(", Type.Name));

	for Item in &Type.Items {
		if !Item.Doc.is_empty() {
			Line(Out, &format!("\t/// {}", Item.Doc));
		}

		Line(
			Out,
			&format!(
				"\t/// Slot `{}` ({}).",
				Item.Name,
				Upper_Snake(&Item.Name)
			),
		);

		Line(Out, &format!("\tpub {},", Rust_Type(&Item.Type)));
	}

	Line(Out, ");");
}


use super::Line::Fn as Line;
use super::Rust_Type::Fn as Rust_Type;
use super::Upper_Snake::Fn as Upper_Snake;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
