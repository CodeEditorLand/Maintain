//! # Contract::Render::Ts_Module: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Module` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Module name of one generated Common TypeScript artifact: drop the crate
/// source prefix and the `.ts` extension, keeping the `Generated/...` path.
pub(super) fn Fn(Relative: &str) -> &str {
	Relative
		.strip_prefix("Element/Common/TypeScript/")
		.unwrap_or(Relative)
		.trim_end_matches(".ts")
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
