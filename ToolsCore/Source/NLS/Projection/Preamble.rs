//! # ToolsCore::NLS::Projection::Preamble: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Preamble` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Canonical banner, digest, source note and schema line.
pub(super) fn Fn(Digest: &str, Source: &str, Schema: &str) -> String {
	Generator().Code_Preamble(
		Some(Digest),
		&[format!("Source: {Source}"), format!("Schema: {Schema}")],
	)
}


use super::Generator::Fn as Generator;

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
