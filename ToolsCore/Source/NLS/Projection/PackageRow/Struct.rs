//! # ToolsCore::NLS::Projection::PackageRow::Struct: one PackageRow row
//!
//! ## Contract
//!
//! - `Struct`: the former `NLS::Projection::PackageRow` row, fields and derives verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `PackageRow` router declares its siblings.

/// One upstream extension manifest NLS message row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Extension directory name under the pinned upstream extensions root.
	pub Extension: String,

	/// Bundle locale: `default` for `package.nls.json`, otherwise the locale
	/// suffix of `package.nls.<locale>.json`.
	pub Locale: String,

	/// Message key as written in the bundle.
	pub Key: String,

	/// Default (English) message text.
	pub Message: String,

	/// Translator comment joined by newlines, or empty when absent.
	pub Comment: String,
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
