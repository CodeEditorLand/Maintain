//! # ToolsCore::NLS::Projection::LocaleRow::Kind: canonical Container kind for one LocaleRow row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only; the `LocaleRow` router owns the row contract.

// Canonical ToolsCoreLocaleRow Container kind (`Body = LocaleRow`).
Carrier::Define_Container_Kind!(
	Kind,
	"ToolsCoreLocaleRow",
	super::Struct::Struct,
	Columns = ["ID", "Folder", "Translation", "Default"],
	Validate = super::Validate::Fn
);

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
