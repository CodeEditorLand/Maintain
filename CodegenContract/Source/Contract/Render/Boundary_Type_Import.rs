//! # Contract::Render::Boundary_Type_Import: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Boundary_Type_Import` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Import `type JSONValue` from the shared Boundary owner.
pub(super) fn Fn() -> String {
	String::from(
		"import {\n\ttype JSONValue,\n} from \"../../../Function/Boundary.js\";\n\n",
	)
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
