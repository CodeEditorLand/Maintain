//! # Contract::Render::Render_Ts_Chunks: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Render_Ts_Chunks` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render independent TypeScript type chunks concurrently on the shared
/// Maintain pool and concatenate them in schema order, so the module bytes
/// equal a sequential pass.
pub(super) fn Fn(Types: &[&Type_Def]) -> String {
	let Chunks: Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(Types, |Type| {
		Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(
			Render_Ts_Chunk(Type),
		)
	})
	.unwrap_or_else(|_| {
		Types.iter().map(|Type| Render_Ts_Chunk(Type)).collect()
	});

	Chunks.concat()
}


use super::Render_Ts_Chunk::Fn as Render_Ts_Chunk;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
