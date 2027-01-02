//! # Contract::Render::Ts_Header: one helper leaf of the Contract renderer
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Ts_Header` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the JSDoc module header placed directly under the provenance lines of
/// one generated TypeScript artifact.
pub(super) fn Fn(
	Relative: &str,

	Summary: &str,

	Contract: &[String],

	Limits: &[String],
) -> String {
	let mut Out = String::from("/**\n");

	Out.push_str(&format!(
		" * # {}: {Summary}\n *\n * @module {}\n *\n * ## Contract\n *\n",
		Ts_Title(Relative),
		Ts_Module(Relative),
	));

	for Bullet in Contract {
		Out.push_str(&format!(" * - {Bullet}\n"));
	}

	Out.push_str(" *\n * ## Limits\n *\n");

	for Bullet in Limits {
		Out.push_str(&format!(" * - {Bullet}\n"));
	}

	Out.push_str(" */\n");

	Out
}


use super::Ts_Title::Fn as Ts_Title;
use super::Ts_Module::Fn as Ts_Module;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
