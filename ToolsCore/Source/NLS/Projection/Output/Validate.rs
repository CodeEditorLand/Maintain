//! # ToolsCore::NLS::Projection::Output::Validate: validate one Output row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_Output` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::Output`.

/// Validates one Output row: Digest is required.
pub fn Fn(Body: &Output) -> Result<(), String> {
	if Body.Digest.trim().is_empty() {
		return Err(String::from("ToolsCoreOutput: Digest is required"));
	}

	Ok(())
}


use super::Struct::Struct as Output;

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
