//! # Contract::Render::Runtime_Import: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Runtime_Import` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Import the compact codec factories a rendered module body calls.
pub(super) fn Fn(Body: &str) -> String {
	let mut Names: Vec<&str> = Vec::new();

	if Body.contains("Define_Codec<") {
		Names.push("Define_Codec");
	}

	if Body.contains("Define_Container_Codec<") {
		Names.push("Define_Container_Codec");
	}

	if Body.contains("Define_Tuple_Codec<") {
		Names.push("Define_Tuple_Codec");
	}

	if Body.contains("Define_Tuple_Container_Codec<") {
		Names.push("Define_Tuple_Container_Codec");
	}

	if Names.is_empty() {
		return String::new();
	}

	let mut Out = String::from("import {\n");

	for Name in Names {
		let _ = write!(Out, "\t{Name},\n");
	}

	Out.push_str("} from \"./CodecRuntime.js\";\n\n");

	Out
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
