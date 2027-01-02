//! # ToolsCore::NLS::Projection::Distinct_Message_Keys: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Distinct_Message_Keys` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Distinct message keys across the pinned bundles, sorted.
pub(super) fn Fn(Packages: &[PackageRow]) -> Vec<&str> {
	{
		let Eliminated: BBTreeSet<&str> =
			Packages.iter().map(|Each| Each.Key.as_str()).collect();

		Eliminated
	}
	.into_iter()
	.collect()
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
