//! # ToolsCore::NLS::Projection::Upstream_Extensions: one authored NLS projection constant leaf
//!
//! ## Contract
//!
//! - `Const`: preserves the former `NLS::Projection::UPSTREAM_EXTENSIONS` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Pinned upstream extension root relative to the Land root.
pub const Const: &str =
	"Dependency/Microsoft/Dependency/Editor/extensions";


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
