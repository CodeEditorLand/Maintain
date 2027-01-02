//! # ToolsCore::NLS::Projection::Generator: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Generator` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Canonical provenance generator for the NLS projections.
pub(super) fn Fn() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		GENERATOR_ID,
		GENERATOR_VERSION,
		DOMAIN_ID,
		REGEN,
	)
	.With_Policy("CheckedIn")
}


use super::Generator_ID::Const as GENERATOR_ID;
use super::Generator_Version::Const as GENERATOR_VERSION;
use super::Domain_ID::Const as DOMAIN_ID;
use super::Regen::Const as REGEN;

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
