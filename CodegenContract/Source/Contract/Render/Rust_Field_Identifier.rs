//! # Contract::Render::Rust_Field_Identifier: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Rust_Field_Identifier` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Rust field identifier for a snake_case wire name; keywords use raw
/// identifiers.
pub(super) fn Fn(Name: &str) -> String {
	let Snake = Snake(Name);

	let Keyword = matches!(
		Snake.as_str(),
		"abstract"
			| "as"
			| "async"
			| "await"
			| "become"
			| "box"
			| "break"
			| "const"
			| "continue"
			| "do"
			| "dyn"
			| "else"
			| "enum"
			| "extern"
			| "final"
			| "fn"
			| "for"
			| "if"
			| "impl"
			| "in"
			| "let"
			| "loop"
			| "macro"
			| "match"
			| "mod"
			| "move"
			| "mut"
			| "override"
			| "priv"
			| "pub"
			| "ref"
			| "return"
			| "static"
			| "struct"
			| "trait"
			| "try"
			| "type"
			| "typeof"
			| "union"
			| "unsafe"
			| "unsized"
			| "use"
			| "virtual"
			| "where"
			| "while"
			| "yield"
	);

	if Keyword { format!("r#{Snake}") } else { Snake }
}


use super::Snake::Fn as Snake;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
