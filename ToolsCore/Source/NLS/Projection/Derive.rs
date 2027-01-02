//! # ToolsCore::NLS::Projection::Derive: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Derive` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Derive the typed NLS projections from the pinned upstream inputs.
///
/// # Errors
///
/// Returns a labelled error when an upstream input cannot be read, parsed or
/// does not have the expected shape.
pub fn Fn(Root: &Path) -> Result<Output, String> {
	let Packages = Collect_Package_Rows(Root)?;

	let Locales = Collect_Locale_Rows(Root)?;

	let Labels = Collect_Label_Rows();

	let Digest = Digest_Of(&Packages, &Locales, &Labels);

	let mut Derived =
		Output { Packages, Locales, Labels, Digest, Files: Vec::new() };

	Derived.Files = vec![
		OutputFile {
			Path: String::from(RUST_PACKAGE_BUNDLES),

			Text: Render_Rust_Package_Bundles(&Derived),
		},
		OutputFile {
			Path: String::from(RUST_LOCALES),

			Text: Render_Rust_Locales(&Derived),
		},
		OutputFile {
			Path: String::from(TS_PACKAGE_BUNDLES),

			Text: Render_TypeScript_Package_Bundles(&Derived),
		},
		OutputFile {
			Path: String::from(TS_LOCALES),

			Text: Render_TypeScript_Locales(&Derived),
		},
	];

	Ok(Derived)
}


use super::Digest_Of::Fn as Digest_Of;
use super::Collect_Package_Rows::Fn as Collect_Package_Rows;
use super::Collect_Locale_Rows::Fn as Collect_Locale_Rows;
use super::Collect_Label_Rows::Fn as Collect_Label_Rows;
use super::Render_Rust_Package_Bundles::Fn as Render_Rust_Package_Bundles;
use super::Render_Rust_Locales::Fn as Render_Rust_Locales;
use super::Render_TypeScript_Package_Bundles::Fn as Render_TypeScript_Package_Bundles;
use super::Render_TypeScript_Locales::Fn as Render_TypeScript_Locales;
use super::Rust_Package_Bundles::Const as RUST_PACKAGE_BUNDLES;
use super::Rust_Locales::Const as RUST_LOCALES;
use super::TS_Package_Bundles::Const as TS_PACKAGE_BUNDLES;
use super::TS_Locales::Const as TS_LOCALES;
use super::OutputFile::Struct as OutputFile;
use super::Output::Struct as Output;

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
