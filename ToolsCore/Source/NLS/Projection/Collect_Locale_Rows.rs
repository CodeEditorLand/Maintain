//! # ToolsCore::NLS::Projection::Collect_Locale_Rows: one helper leaf of the NLS projection
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Collect_Locale_Rows` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Read the upstream `defaultLanguages` and `extraLanguages` arrays.
pub(super) fn Fn(Root: &Path) -> Result<Vec<LocaleRow>, String> {
	let At = Root.join(UPSTREAM_I18N);

	let Source = Hosted::Scan::File::Text(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Returned =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, &Source, "i18n.ts");

	let Diagnostics = Syntactic::TypeScript::Parse::Report::Fn(&Returned);

	if !Diagnostics.is_empty() {
		return Err(Diagnostics
			.iter()
			.map(|Each| {
				format!(
					"{}:{}: {}",
					Each.Body.Start, Each.Body.End, Each.Body.Message
				)
			})
			.collect::<Vec<_>>()
			.join("; "));
	}

	let mut Visitor = Locale_Visitor {
		Rows: Vec::new(),

		Found_Default: false,

		Found_Extra: false,
	};

	Syntactic::TypeScript::Traverse::Fn(&Returned.program, &mut Visitor);

	if !Visitor.Found_Default || !Visitor.Found_Extra {
		return Err(format!(
			"{}: expected `defaultLanguages` and `extraLanguages` arrays",
			At.display()
		));
	}

	Ok(Visitor.Rows)
}


use super::Upstream_I18N::Const as UPSTREAM_I18N;
use super::LocaleRow::Struct as LocaleRow;
use super::Locale_Visitor::Struct as Locale_Visitor;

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
