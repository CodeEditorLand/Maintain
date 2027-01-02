//! # ToolsCore::NLS::Projection::OutputFile::Struct: one OutputFile row
//!
//! ## Contract
//!
//! - `Struct`: the former `NLS::Projection::OutputFile` row, fields and derives verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `OutputFile` router declares its siblings.

/// One rendered generated file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Repo-relative output path.
	pub Path: String,

	/// Complete file text, trailing newline included.
	pub Text: String,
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
