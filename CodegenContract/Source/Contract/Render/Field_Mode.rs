//! # Contract::Render::Field_Mode: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Field_Mode` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Compact field mode: 0 required, 1 required nullable/JSON, 2 optional,
/// 3 optional nullable/JSON.
pub(super) fn Fn(Field: &Field) -> u8 {
	let JSON = Is_JSON(&Field.Type);

	if Field.Optional && (Field.Nullable || JSON) {
		3
	} else if Field.Optional {
		2
	} else if Field.Nullable || JSON {
		1
	} else {
		0
	}
}


use super::Is_JSON::Fn as Is_JSON;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
