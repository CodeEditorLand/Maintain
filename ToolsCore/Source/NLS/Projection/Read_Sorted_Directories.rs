//! # ToolsCore::NLS::Projection::Read_Sorted_Directories: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Read_Sorted_Directories` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Read the sorted subdirectories of one root.
pub(super) fn Fn(Directory: &Path) -> Result<Vec<PathBuf>, String> {
	Ok(Read_Sorted_Entries(Directory)?
		.into_iter()
		.filter(|Each| Each.is_dir())
		.collect())
}


use super::Read_Sorted_Entries::Fn as Read_Sorted_Entries;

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
