//! # ToolsCore::NLS::Projection::Push_Column: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Push_Column` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Append one packed column, sixteen values per line.
pub(super) fn Fn<T: std::fmt::Display>(Out: &mut String, Values: &[T]) {
	for Chunk in Values.chunks(16) {
		let Line: Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}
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
