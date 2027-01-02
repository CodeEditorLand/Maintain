//! # ToolsCore::NLS::Projection::Read_Sorted_Entries: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Read_Sorted_Entries` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Read a directory's entries sorted by filename.
///
/// Kept distinct from `Hosted::Walk::Entries`: NLS derivation must report a
/// missing or unreadable directory as an error instead of silently returning
/// an empty listing.
pub(super) fn Fn(Directory: &Path) -> Result<Vec<PathBuf>, String> {
	let Entries = std::fs::read_dir(Directory)
		.map_err(|Cause| format!("{}: {Cause}", Directory.display()))?;

	let mut Paths = Entries
		.filter_map(|Each| Each.ok().map(|Each| Each.path()))
		.collect::<Vec<_>>();

	Paths.sort_by(|Left, Right| Left.file_name().cmp(&Right.file_name()));

	Ok(Paths)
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
