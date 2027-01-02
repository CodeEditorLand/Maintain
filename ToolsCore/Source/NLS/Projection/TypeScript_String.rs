//! # ToolsCore::NLS::Projection::TypeScript_String: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::TypeScript_String` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// TypeScript string literal for one text value.
pub(super) fn Fn(Text: &str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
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
