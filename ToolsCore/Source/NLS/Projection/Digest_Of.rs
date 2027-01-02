//! # ToolsCore::NLS::Projection::Digest_Of: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Digest_Of` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// SHA-256 over the canonical typed rows in deterministic order.
pub fn Fn(
	Packages: &[PackageRow],

	Locales: &[LocaleRow],

	Labels: &[LabelRow],
) -> String {
	let mut Canonical = String::new();

	for Row in Packages {
		Canonical.push_str(&Row.Extension);

		Canonical.push('\0');

		Canonical.push_str(&Row.Locale);

		Canonical.push('\0');

		Canonical.push_str(&Row.Key);

		Canonical.push('\0');

		Canonical.push_str(&Row.Message);

		Canonical.push('\0');

		Canonical.push_str(&Row.Comment);

		Canonical.push('\n');
	}

	for Row in Locales {
		Canonical.push_str(&Row.ID);

		Canonical.push('\0');

		Canonical.push_str(&Row.Folder);

		Canonical.push('\0');

		Canonical.push_str(&Row.Translation);

		Canonical.push('\0');

		Canonical.push_str(match Row.Default {
			true => "1",

			false => "0",
		});

		Canonical.push('\n');
	}

	for Row in Labels {
		Canonical.push_str(&Row.Alias);

		Canonical.push('\0');

		Canonical.push_str(&Row.Label);

		Canonical.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Canonical.as_bytes())
}


use super::PackageRow::Struct as PackageRow;
use super::LocaleRow::Struct as LocaleRow;
use super::LabelRow::Struct as LabelRow;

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
