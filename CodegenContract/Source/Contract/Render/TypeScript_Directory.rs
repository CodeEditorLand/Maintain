//! # Contract::Render::TypeScript_Directory: one authored Contract renderer constant
//!
//! ## Contract
//!
//! - `Const`: the former `Contract::Render::TypeScript_Directory` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Repository-relative directory of the generated per-family TypeScript
/// modules.
pub const Const: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage";


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
