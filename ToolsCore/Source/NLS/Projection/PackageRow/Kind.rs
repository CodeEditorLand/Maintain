//! # ToolsCore::NLS::Projection::PackageRow::Kind: canonical Container kind for one PackageRow row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only; the `PackageRow` router owns the row contract.

// Canonical ToolsCorePackageRow Container kind (`Body = PackageRow`).
Carrier::Define_Container_Kind!(
	Kind,
	"ToolsCorePackageRow",
	super::Struct::Struct,
	Columns = ["Extension", "Locale", "Key", "Message", "Comment"],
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
