//! # ToolsCore::NLS::Projection::Render_Rust_Locales: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Render_Rust_Locales` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Render the Rust locale registry projection.
pub fn Fn(Derived: &Output) -> String {
	let mut Out = String::from(
		"//! # Common::Generated::NLS::Locales: generated locale registry\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA`, `DIGEST`, `UPSTREAM_LOCALE_COUNT` and `LABEL_COUNT`: schema tag,\n\
//!   canonical row digest and row counts.\n\
//! - `UPSTREAM_LOCALES`: upstream `build/lib/i18n.ts` locale rows in source\n\
//!   order; `Find_Upstream_Locale(ID)` matches one id case-insensitively.\n\
//! - `LOCALE_LABELS`: authored display-label rows sorted by alias;\n\
//!   `Find_Locale_Label(ID)` matches one alias case-insensitively.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Common::Localization::Resolver` owns runtime locale-label\n\
//!   resolution and bundle fallback over these rows.\n\
//! - Generated; edit the pinned upstream locale registry or the authored\n\
//!   `LocaleLabels` rows and regenerate with\n\
//!   `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`.\n",
	);

	Out.push_str(&Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts + Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
		LOCALE_SCHEMA,
	));

	Out.push_str("/// Schema tag of the generated locale registry.\n");

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		Rust_String(LOCALE_SCHEMA)
	);

	Out.push_str("/// SHA-256 of the canonical typed rows.\n");

	let _ = write!(
		Out,
		"pub const DIGEST:&str = {};\n\n",
		Rust_String(&Derived.Digest)
	);

	Out.push_str("/// Number of upstream build locale rows.\n");

	let _ = write!(
		Out,
		"pub const UPSTREAM_LOCALE_COUNT:usize = {};\n\n",
		Derived.Locales.len()
	);

	Out.push_str("/// Number of authored locale display-label aliases.\n");

	let _ = write!(
		Out,
		"pub const LABEL_COUNT:usize = {};\n\n",
		Derived.Labels.len()
	);

	Out.push_str(
		"/// One upstream build locale row from `build/lib/i18n.ts`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Upstream_Locale {\n\tpub ID:&'static str,\n\tpub Folder:&'static str,\n\tpub Translation:&'static str,\n\tpub Default:bool,\n}\n\n",
	);

	Out.push_str(
		"/// One authored locale display-label alias.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Locale_Label {\n\tpub Alias:&'static str,\n\tpub Label:&'static str,\n}\n\n",
	);

	let mut Strings: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Locale_ID: Vec<u16> = Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Folder: Vec<u16> = Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Translation: Vec<u16> =
		Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Default: Vec<u8> = Vec::with_capacity(Derived.Locales.len());

	for Row in &Derived.Locales {
		Locale_ID.push(Intern(&Row.ID, &mut Strings, &mut Seen));

		Locale_Folder.push(Intern(&Row.Folder, &mut Strings, &mut Seen));

		Locale_Translation.push(Intern(
			&Row.Translation,
			&mut Strings,
			&mut Seen,
		));

		Locale_Default.push(match Row.Default {
			true => 1,

			false => 0,
		});
	}

	let mut Label_Alias: Vec<u16> = Vec::with_capacity(Derived.Labels.len());

	let mut Label_Label: Vec<u16> = Vec::with_capacity(Derived.Labels.len());

	for Row in &Derived.Labels {
		Label_Alias.push(Intern(&Row.Alias, &mut Strings, &mut Seen));

		Label_Label.push(Intern(&Row.Label, &mut Strings, &mut Seen));
	}

	Out.push_str(
		"/// Shared locale string pool.\nconst STRINGS:&[&str] = &[\n",
	);

	for Value in &Strings {
		let _ = writeln!(Out, "\t{},", Rust_String(Value));
	}

	Out.push_str("];\n\n");

	for (Name, Values) in [
		("LOCALE_ID", &Locale_ID),
		("LOCALE_FOLDER", &Locale_Folder),
		("LOCALE_TRANSLATION", &Locale_Translation),
	] {
		let _ = writeln!(
			Out,
			"/// Packed column {Name} in row order.\nconst {Name}:&[u16] = &["
		);

		Push_Column(&mut Out, Values);

		Out.push_str("];\n\n");
	}

	let _ = writeln!(
		Out,
		"/// Packed column LOCALE_DEFAULT in row order.\nconst LOCALE_DEFAULT:&[u8] = &["
	);

	Push_Column(&mut Out, &Locale_Default);

	Out.push_str("];\n\n");

	for (Name, Values) in
		[("LABEL_ALIAS", &Label_Alias), ("LABEL_LABEL", &Label_Label)]
	{
		let _ = writeln!(
			Out,
			"/// Packed column {Name} in row order.\nconst {Name}:&[u16] = &["
		);

		Push_Column(&mut Out, Values);

		Out.push_str("];\n\n");
	}

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Locale_Count = Derived.Locales.len();

	let _ = writeln!(
		Out,
		"const fn Build_Upstream_Locales() -> [Upstream_Locale; {Locale_Count}] {{\n\tlet mut Rows:[Upstream_Locale; {Locale_Count}] = [Upstream_Locale {{\n\t\tID:\"\",\n\t\tFolder:\"\",\n\t\tTranslation:\"\",\n\t\tDefault:false,\n\t}}; {Locale_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Locale_Count} {{\n\t\tRows[Index] = Upstream_Locale {{\n\t\t\tID:Text(STRINGS, LOCALE_ID, Index),\n\t\t\tFolder:Text(STRINGS, LOCALE_FOLDER, Index),\n\t\t\tTranslation:Text(STRINGS, LOCALE_TRANSLATION, Index),\n\t\t\tDefault:LOCALE_DEFAULT[Index] != 0,\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Upstream build locale rows in source order.\npub const UPSTREAM_LOCALES:&[Upstream_Locale] = &Build_Upstream_Locales();\n\n");

	let Label_Count = Derived.Labels.len();

	let _ = writeln!(
		Out,
		"const fn Build_Locale_Labels() -> [Locale_Label; {Label_Count}] {{\n\tlet mut Rows:[Locale_Label; {Label_Count}] = [Locale_Label {{\n\t\tAlias:\"\",\n\t\tLabel:\"\",\n\t}}; {Label_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Label_Count} {{\n\t\tRows[Index] = Locale_Label {{\n\t\t\tAlias:Text(STRINGS, LABEL_ALIAS, Index),\n\t\t\tLabel:Text(STRINGS, LABEL_LABEL, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Authored locale display-label rows, sorted by alias.\npub const LOCALE_LABELS:&[Locale_Label] = &Build_Locale_Labels();\n\n");

	Out.push_str("/// The upstream build locale row for one id, case-insensitive.\npub fn Find_Upstream_Locale(ID:&str) -> Option<&'static Upstream_Locale> {\n\tUPSTREAM_LOCALES\n\t\t.iter()\n\t\t.find(|Each| Each.ID.eq_ignore_ascii_case(ID))\n}\n\n");

	Out.push_str("/// The display label for one locale identifier alias, case-insensitive.\npub fn Find_Locale_Label(ID:&str) -> Option<&'static str> {\n\tLOCALE_LABELS\n\t\t.iter()\n\t\t.find(|Each| Each.Alias.eq_ignore_ascii_case(ID))\n\t\t.map(|Each| Each.Label)\n}\n");

	Out
}


use super::Preamble::Fn as Preamble;
use super::Rust_String::Fn as Rust_String;
use super::Push_Column::Fn as Push_Column;
use super::Intern::Fn as Intern;
use super::Locale_Schema::Const as LOCALE_SCHEMA;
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
