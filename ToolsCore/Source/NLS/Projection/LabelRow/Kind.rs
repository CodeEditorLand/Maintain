//! # ToolsCore::NLS::Projection::LabelRow::Kind: canonical Container kind for one LabelRow row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only; the `LabelRow` router owns the row contract.

// Canonical ToolsCoreLabelRow Container kind (`Body = LabelRow`).
Carrier::Define_Container_Kind!(
	Kind,
	"ToolsCoreLabelRow",
	super::Struct::Struct,
	Columns = ["Alias", "Label"],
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
