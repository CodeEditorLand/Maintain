//! # Contract::Render::Render_Ts_Struct: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Struct` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Out: &mut String, Type: &Type_Def) {
	let Name = Type.Name.as_str();

	let Body_Type = format!("{Name}Body");

	Line(Out, &format!("export interface {Body_Type} {{"));

	for Field in &Type.Fields {
		let Base = Ts_Type(&Field.Type);

		let With_Null =
			if Field.Nullable { format!("{Base} | null") } else { Base };

		let Mark = if Field.Optional { "?" } else { "" };

		if !Field.Doc.is_empty() {
			Line(Out, &format!("\t/** {} */", Field.Doc));
		}

		Line(Out, &format!("\t{}{}: {};", Field.Name, Mark, With_Null));
	}

	Line(Out, "}\n");

	Render_Ts_Row_Kind(Out, Name, &Body_Type);

	Line(
		Out,
		&format!(
			"export const {Name}Codec: Codec<{Name}> = Define_Container_Codec<{Name}Kind>(\"{Name}\", ["
		),
	);

	for Field in &Type.Fields {
		let Mode = Field_Mode(Field);

		let Spec = Ts_Type_Spec(&Field.Type);

		let Aliases = match Field.Alias.is_empty() {
			true => String::new(),

			false => {
				let Names: Vec<String> = Field
					.Alias
					.iter()
					.map(|Alias| format!("\"{Alias}\""))
					.collect();

				format!(", [{}]", Names.join(", "))
			},
		};

		Line(Out, &format!("\t[\"{}\", {Mode}, {Spec}{Aliases}],", Field.Name));
	}

	Line(Out, &format!("], Create{Name});\n"));
}


use super::Line::Fn as Line;
use super::Ts_Type::Fn as Ts_Type;
use super::Field_Mode::Fn as Field_Mode;
use super::Ts_Type_Spec::Fn as Ts_Type_Spec;
use super::Render_Ts_Row_Kind::Fn as Render_Ts_Row_Kind;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
