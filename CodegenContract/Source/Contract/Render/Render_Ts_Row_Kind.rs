//! # Contract::Render::Render_Ts_Row_Kind: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Row_Kind` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the canonical Container row kind, alias, factory and codec header
/// shared by struct and tuple DTOs.
pub(super) fn Fn(Out: &mut String, Name: &str, Body_Type: &str) {
	Line(
		Out,
		&format!(
			"export interface {Name}Kind extends Kind {{\n\treadonly Body: {Body_Type};\n\treadonly Name: \"{Name}\";\n\treadonly Facets: NoFacets;\n}}\n"
		),
	);

	Line(Out, &format!("export type {Name} = Container<{Name}Kind>;\n"));

	Line(
		Out,
		&format!(
			"export const Create{Name} = (NoticeID: NoticeID, Body: {Body_Type}, Slots: ContainerSlots<{Name}Kind> = {{}}): {Name} => CreateContainer<{Name}Kind>(NoticeID, Body, Slots);\n"
		),
	);
}


use super::Line::Fn as Line;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
