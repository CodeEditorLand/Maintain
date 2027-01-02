//! # Contract::Render::Ts_Title: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Title` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Repository-relative title path of one generated Common TypeScript artifact:
/// drop the `Element/` crate directory so the title starts with the crate name.
pub(super) fn Fn(Relative: &str) -> &str {
	Relative.strip_prefix("Element/").unwrap_or(Relative)
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
