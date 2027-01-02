//! # Contract::Render::Ts_Preamble: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Preamble` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render one provenance preamble followed directly by its module header and
/// one blank line before imports or code.
pub(super) fn Fn(Notes: &[String], Header: &str) -> String {
	let mut Out = Generator().Code_Preamble(None, Notes);

	if Out.ends_with("\n\n") {
		Out.pop();
	}

	Out.push_str(Header);

	Out.push('\n');

	Out
}


use super::Generator::Fn as Generator;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
