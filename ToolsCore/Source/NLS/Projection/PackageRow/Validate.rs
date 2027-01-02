//! # ToolsCore::NLS::Projection::PackageRow::Validate: validate one PackageRow row
//!
//! ## Contract
//!
//! - `Fn`: the former `Validate_PackageRow` validator verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::PackageRow`.

/// Validates one PackageRow row: Key is required.
pub fn Fn(Body: &PackageRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("ToolsCorePackageRow: Key is required"));
	}

	Ok(())
}


use super::Struct::Struct as PackageRow;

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
