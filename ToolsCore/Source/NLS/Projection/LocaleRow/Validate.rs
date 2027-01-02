//! # ToolsCore::NLS::Projection::LocaleRow::Validate: validate one LocaleRow row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_LocaleRow` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::LocaleRow`.

/// Validates one LocaleRow row: ID is required.
pub fn Fn(Body: &LocaleRow) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ToolsCoreLocaleRow: ID is required"));
	}

	Ok(())
}


use super::Struct::Struct as LocaleRow;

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
