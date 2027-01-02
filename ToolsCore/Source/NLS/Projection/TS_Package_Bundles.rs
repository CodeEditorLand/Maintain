//! # ToolsCore::NLS::Projection::TS_Package_Bundles: one authored NLS projection constant leaf
//!
//! ## Contract
//!
//! - `Const`: preserves the former `NLS::Projection::TS_PACKAGE_BUNDLES` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Generated TypeScript extension manifest NLS bundle projection.
pub const Const: &str =
	"Element/Sky/Source/Generated/NLS/PackageBundles.ts";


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
