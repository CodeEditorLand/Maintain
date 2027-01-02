//! # ToolsCore::NLS::Projection::LabelRow::Struct: one LabelRow row
//!
//! ## Contract
//!
//! - `Struct`: the former `NLS::Projection::LabelRow` row, fields and derives verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `LabelRow` router declares its siblings.

/// One authored locale display-label row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Accepted locale identifier alias (lowercase).
	pub Alias: String,

	/// Human-readable display label.
	pub Label: String,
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
