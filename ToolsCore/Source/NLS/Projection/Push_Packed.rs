//! # ToolsCore::NLS::Projection::Push_Packed: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Push_Packed` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Append greedily packed tokens, one line per ~100 columns.
pub(super) fn Fn(Out: &mut String, Tokens: &[String]) {
	let mut Line = String::from("\t");

	for Token in Tokens {
		if Line.len() > 1 && Line.len() + Token.len() + 2 > 100 {
			Out.push_str(&Line);

			Out.push('\n');

			Line = String::from("\t");
		}

		Line.push_str(Token);

		Line.push_str(", ");
	}

	if Line.len() > 1 {
		Out.push_str(&Line);

		Out.push('\n');
	}
}


use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ArrayExpressionElement,
		BindingPattern,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::Visit,
};
use Common::Localization::LocaleLabels::LOCALE_LABELS;
