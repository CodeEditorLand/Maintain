//! # ToolsCore::NLS::Projection::Locale_Of_File: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Locale_Of_File` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// The bundle locale of one upstream `package.nls*.json` filename.
pub(super) fn Fn(Name: &str) -> Option<&str> {
	if Name == "package.nls.json" {
		return Some("default");
	}

	let Locale = Name.strip_prefix("package.nls.")?.strip_suffix(".json")?;

	if Locale.is_empty() {
		return None;
	}

	Some(Locale)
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
