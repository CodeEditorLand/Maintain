//! # ToolsCore::NLS::Projection::Bundle_Counts: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Bundle_Counts` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Distinct extensions and bundles in sorted rows.
pub(super) fn Fn(Packages: &[PackageRow]) -> (usize, usize) {
	let mut Mut = BBTreeSet::new();

	let Extensions: BBTreeSet<&str> =
		Packages.iter().map(|Each| Each.Extension.as_str()).collect();

	for Row in Packages {
		Mut.insert((Row.Extension.as_str(), Row.Locale.as_str()));
	}

	(Extensions.len(), Mut.len())
}


use super::PackageRow::Struct as PackageRow;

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
