//! # ToolsCore::NLS::Projection::Output::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: `Carrier::Row` of the `Output` Container kind.
//!
//! ## Limits
//!
//! - Alias only; the `Output` router owns the row contract.

/// Canonical Container row for one Output.
pub type Type = Carrier::Row<Kind>;


use super::Kind::Kind;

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
