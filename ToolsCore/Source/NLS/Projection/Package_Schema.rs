//! # ToolsCore::NLS::Projection::Package_Schema: one authored NLS projection constant leaf
//!
//! ## Contract
//!
//! - `Const`: preserves the former `NLS::Projection::PACKAGE_SCHEMA` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Schema tag of the generated extension manifest NLS bundle table.
pub const Const: &str = "Land.NLS.PackageBundles/1";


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
