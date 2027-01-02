//! # ToolsCore::NLS::Projection::LocaleRow::Struct: one LocaleRow row
//!
//! ## Contract
//!
//! - `Struct`: the former `NLS::Projection::LocaleRow` row, fields and derives verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `LocaleRow` router declares its siblings.

/// One upstream build locale row from `build/lib/i18n.ts`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Language-pack id (for example `zh-tw`).
	pub ID: String,

	/// Language-specific folder name; the id when upstream omits it.
	pub Folder: String,

	/// Translation-tool id; the id when upstream omits it.
	pub Translation: String,

	/// Whether the row comes from `defaultLanguages` rather than
	/// `extraLanguages`.
	pub Default: bool,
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
