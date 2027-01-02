//! # ToolsCore::NLS::Projection::OutputFile::Validate: validate one OutputFile row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_OutputFile` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::OutputFile`.

/// Validates one OutputFile row: Path is required.
pub fn Fn(Body: &OutputFile) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ToolsCoreOutputFile: Path is required"));
	}

	Ok(())
}


use super::Struct::Struct as OutputFile;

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
