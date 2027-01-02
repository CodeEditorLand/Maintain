//! # Contract::Render::Render_Rust_Chunk: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Rust_Chunk` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render one type's Rust block into its own chunk.
pub(super) fn Fn(Type: &Type_Def) -> String {
	let mut Chunk = String::new();

	if !Type.Doc.is_empty() {
		Line(&mut Chunk, &format!("/// {}", Type.Doc));
	}

	Line(
		&mut Chunk,
		"#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]",
	);

	if Type.Kind == "struct" {
		Line(&mut Chunk, "#[serde(rename_all = \"camelCase\")]");

		Render_Rust_Struct(&mut Chunk, Type);
	} else if Type.Kind == "tuple" {
		Render_Rust_Tuple(&mut Chunk, Type);
	}

	Line(&mut Chunk, "");

	Chunk
}


use super::Line::Fn as Line;
use super::Render_Rust_Struct::Fn as Render_Rust_Struct;
use super::Render_Rust_Tuple::Fn as Render_Rust_Tuple;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
