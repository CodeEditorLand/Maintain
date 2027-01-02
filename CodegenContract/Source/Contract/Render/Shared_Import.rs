//! # Contract::Render::Shared_Import: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Shared_Import` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Import the shared runtime surface and shared DTO types a family uses.
pub(super) fn Fn(
	Refs: &BBTreeSet<String>,

	Needs_Codec: bool,

	Needs_JSONValue: bool,
) -> String {
	let mut Specifiers: Vec<(String, String)> = Vec::new();

	for Ref in Refs {
		Specifiers.push((Ref.clone(), format!("{Ref}Codec")));

		Specifiers.push((Ref.clone(), format!("type {Ref}")));
	}

	if Needs_Codec {
		Specifiers.push((String::from("Codec"), String::from("type Codec")));
	}

	if Needs_JSONValue {
		Specifiers
			.push((String::from("JSONValue"), String::from("type JSONValue")));
	}

	Specifiers.sort();

	let mut Out = String::from("import {\n");

	for (_, Spec) in Specifiers {
		let _ = write!(Out, "\t{Spec},\n");
	}

	Out.push_str("} from \"./Shared.js\";\n\n");

	Out
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
