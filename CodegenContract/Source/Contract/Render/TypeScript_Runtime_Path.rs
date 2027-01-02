//! # Contract::Render::TypeScript_Runtime_Path: one authored Contract renderer constant
//!
//! ## Contract
//!
//! - `Const`: the former `Contract::Render::TypeScript_Runtime_Path` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Repository-relative path of the generated shared compact codec runtime
/// module.
pub const Const: &str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts";


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
