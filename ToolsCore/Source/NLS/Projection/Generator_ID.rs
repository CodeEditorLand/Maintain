//! # ToolsCore::NLS::Projection::Generator_ID: one authored NLS projection constant leaf
//!
//! ## Contract
//!
//! - `Const`: preserves the former `NLS::Projection::GENERATOR_ID` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Generator identity recorded in the provenance banner.
pub const Const: &str = "Maintain Tools NLS";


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
