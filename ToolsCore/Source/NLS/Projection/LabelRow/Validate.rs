//! # ToolsCore::NLS::Projection::LabelRow::Validate: validate one LabelRow row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_LabelRow` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::LabelRow`.

/// Validates one LabelRow row: Label is required.
pub fn Fn(Body: &LabelRow) -> Result<(), String> {
	if Body.Label.trim().is_empty() {
		return Err(String::from("ToolsCoreLabelRow: Label is required"));
	}

	Ok(())
}


use super::Struct::Struct as LabelRow;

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
