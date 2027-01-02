//! # Contract::Render::Render_Ts_Chunk: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Chunk` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render one type's TypeScript block into its own chunk.
pub(super) fn Fn(Type: &Type_Def) -> String {
	let mut Chunk = String::new();

	Render_Ts_Type(&mut Chunk, Type);

	Chunk
}


use super::Render_Ts_Type::Fn as Render_Ts_Type;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
