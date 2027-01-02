//! # ToolsCore::NLS::Projection::Output::Struct: one Output row
//!
//! ## Contract
//!
//! - `Struct`: the former `NLS::Projection::Output` row, fields and derives verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Output` router declares its siblings.

/// Typed rows, digest and rendered files of one projection derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Extension manifest NLS rows sorted by extension, locale and key.
	pub Packages: Vec<PackageRow>,

	/// Upstream build locale rows in source order.
	pub Locales: Vec<LocaleRow>,

	/// Authored display-label rows sorted by alias.
	pub Labels: Vec<LabelRow>,

	/// SHA-256 of the canonical typed rows.
	pub Digest: String,

	/// The four rendered generated files.
	pub Files: Vec<OutputFile>,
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
