//! # Contract::Render::Render_Rust_Struct: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Rust_Struct` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

pub(super) fn Fn(Out: &mut String, Type: &Type_Def) {
	Line(Out, &format!("pub struct {} {{", Type.Name));

	for Field in &Type.Fields {
		if !Field.Doc.is_empty() {
			Line(Out, &format!("\t/// {}", Field.Doc));
		}

		let Rust_Name = Snake(&Field.Name);

		let mut Attrs: Vec<String> = Vec::new();

		// `rename_all = "camelCase"` cannot round-trip acronym suffixes such
		// as `parentSessionID`; pin the exact wire spelling when it differs.
		if Serde_Camel(&Rust_Name) != Field.Name {
			Attrs.push(format!("rename = \"{}\"", Field.Name));
		}

		Attrs.extend(
			Field.Alias.iter().map(|Alias| format!("alias = \"{Alias}\"")),
		);

		if Field.Optional {
			Attrs.push(String::from("default"));

			Attrs.push(String::from(
				"skip_serializing_if = \"Option::is_none\"",
			));
		} else if Field.Nullable {
			Attrs.push(String::from("default"));
		}

		if !Attrs.is_empty() {
			Line(Out, &format!("\t#[serde({})]", Attrs.join(", ")));
		}

		let Base = Rust_Type(&Field.Type);

		let Rust_Field = if Field.Optional || Field.Nullable {
			format!("Option<{Base}>")
		} else {
			Base
		};

		Line(
			Out,
			&format!(
				"\tpub {}: {Rust_Field},",
				Rust_Field_Identifier(&Field.Name)
			),
		);
	}

	Line(Out, "}");
}


use super::Line::Fn as Line;
use super::Rust_Type::Fn as Rust_Type;
use super::Snake::Fn as Snake;
use super::Serde_Camel::Fn as Serde_Camel;
use super::Rust_Field_Identifier::Fn as Rust_Field_Identifier;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
