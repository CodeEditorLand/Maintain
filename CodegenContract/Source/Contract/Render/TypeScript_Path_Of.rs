//! # Contract::Render::TypeScript_Path_Of: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::TypeScript_Path_Of` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Repository-relative path of one generated contract-family TypeScript module.
pub fn Fn(Family: &str) -> String {
	format!("{TypeScript_Directory}/{Family}.ts")
}


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
