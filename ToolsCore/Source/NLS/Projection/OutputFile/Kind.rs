//! # ToolsCore::NLS::Projection::OutputFile::Kind: canonical Container kind for one OutputFile row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only; the `OutputFile` router owns the row contract.

// Canonical ToolsCoreOutputFile Container kind (`Body = OutputFile`).
Carrier::Define_Container_Kind!(
	Kind,
	"ToolsCoreOutputFile",
	super::Struct::Struct,
	Columns = ["Path", "Text"],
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
