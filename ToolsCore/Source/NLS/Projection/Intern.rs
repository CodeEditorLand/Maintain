//! # ToolsCore::NLS::Projection::Intern: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Intern` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Intern one string into the shared NLS pool and return its `u16` index.
pub(super) fn Fn(
	Value: &str,

	Strings: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, u16>,
) -> u16 {
	if let Some(Index) = Seen.get(Value) {
		return *Index;
	}

	let Index = u16::try_from(Strings.len()).unwrap_or_else(|_| {
		panic!("NLS package bundle string pool exceeds u16::MAX entries")
	});

	Strings.push(Value.to_string());

	Seen.insert(Value.to_string(), Index);

	Index
}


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
