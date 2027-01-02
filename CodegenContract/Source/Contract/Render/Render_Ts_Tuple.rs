//! # Contract::Render::Render_Ts_Tuple: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Tuple` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Out: &mut String, Type: &Type_Def) {
	let Name = Type.Name.as_str();

	let Body_Type = format!("{Name}Body");

	let Slots = Type
		.Items
		.iter()
		.map(|Item| format!("{}: {}", Item.Name, Ts_Type(&Item.Type)))
		.collect::<Vec<_>>()
		.join(", ");

	Line(Out, &format!("export type {Body_Type} = [{Slots}];\n"));

	Render_Ts_Row_Kind(Out, Name, &Body_Type);

	Line(
		Out,
		&format!(
			"export const {Name}Codec: Codec<{Name}> = Define_Tuple_Container_Codec<{Name}Kind>(\"{Name}\", ["
		),
	);

	for Item in &Type.Items {
		Line(Out, &format!("\t{},", Ts_Type_Spec(&Item.Type)));
	}

	Line(Out, &format!("], Create{Name});\n"));
}


use super::Line::Fn as Line;
use super::Ts_Type::Fn as Ts_Type;
use super::Ts_Type_Spec::Fn as Ts_Type_Spec;
use super::Render_Ts_Row_Kind::Fn as Render_Ts_Row_Kind;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
