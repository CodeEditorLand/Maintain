//! # Contract::Render::Count: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Count` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Number of check rows at one level.
pub(super) fn Fn(Output: &Output, Level: &str) -> usize {
	Output.Checks.iter().filter(|Each| Each.Level == Level).count()
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
