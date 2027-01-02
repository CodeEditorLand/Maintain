//! # ToolsCore::NLS::Projection::Output::Kind: canonical Container kind for one Output row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only; the `Output` router owns the row contract.

// Canonical ToolsCoreOutput Container kind (`Body = Output`).
Carrier::Define_Container_Kind!(
	Kind,
	"ToolsCoreOutput",
	super::Struct::Struct,
	Columns = ["Packages", "Locales", "Labels", "Digest", "Files"],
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
