//! # ToolsCore::NLS::Projection::Collect_Label_Rows: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Collect_Label_Rows` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Fold the authored display-label registry into sorted typed rows.
pub(super) fn Fn() -> Vec<LabelRow> {
	let mut Rows: Vec<LabelRow> = LOCALE_LABELS
		.iter()
		.map(|(Alias, Label)| {
			LabelRow {
				Alias: (*Alias).to_string(),
				Label: (*Label).to_string(),
			}
		})
		.collect();

	Rows.sort_by(|Left, Right| Left.Alias.cmp(&Right.Alias));

	Rows
}


use super::LabelRow::Struct as LabelRow;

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
