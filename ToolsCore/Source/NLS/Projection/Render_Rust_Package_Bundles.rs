//! # ToolsCore::NLS::Projection::Render_Rust_Package_Bundles: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Render_Rust_Package_Bundles` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Render the Rust extension manifest NLS bundle projection.
pub fn Fn(Derived: &Output) -> String {
	let (Extensions, Bundles) = Bundle_Counts(&Derived.Packages);

	let Message_Keys = Distinct_Message_Keys(&Derived.Packages);

	let mut Out = String::from(
		"//! # Common::Generated::NLS::PackageBundles: generated extension manifest NLS bundle table\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA`, `DIGEST`, `EXTENSION_COUNT`, `BUNDLE_COUNT`, `KEY_COUNT` and\n\
//!   `MESSAGE_KEY_COUNT`: schema tag, canonical row digest and row counts.\n\
//! - `Row`/`ROWS`: every pinned upstream extension manifest NLS message, sorted\n\
//!   by extension, locale and key; `Find_Default_Message` and\n\
//!   `Find_Package_Message` look one message up by extension, locale and typed\n\
//!   key.\n\
//! - `Message_Key`/`MESSAGE_KEYS`/`Find_Message_Key`: the sorted distinct message\n\
//!   keys across the pinned bundles.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Common::Localization::Resolver` owns runtime bundle selection,\n\
//!   placeholder resolution and locale fallback over these rows.\n\
//! - Generated; edit the pinned upstream bundles and regenerate with\n\
//!   `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`.\n",
	);

	Out.push_str(&Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
		PACKAGE_SCHEMA,
	));

	Out.push_str(
		"/// Schema tag of the generated extension manifest NLS bundle table.\n",
	);

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		Rust_String(PACKAGE_SCHEMA)
	);

	Out.push_str("/// SHA-256 of the canonical typed rows.\n");

	let _ = write!(
		Out,
		"pub const DIGEST:&str = {};\n\n",
		Rust_String(&Derived.Digest)
	);

	Out.push_str(
		"/// Number of extensions with a pinned manifest NLS bundle.\n",
	);

	let _ = write!(Out, "pub const EXTENSION_COUNT:usize = {Extensions};\n\n");

	Out.push_str(
		"/// Number of pinned extension bundles (extension x locale).\n",
	);

	let _ = write!(Out, "pub const BUNDLE_COUNT:usize = {Bundles};\n\n");

	Out.push_str("/// Number of pinned extension manifest NLS messages.\n");

	let _ = write!(
		Out,
		"pub const KEY_COUNT:usize = {};\n\n",
		Derived.Packages.len()
	);

	Out.push_str(
		"/// Number of distinct message keys across the pinned extension bundles.\n",
	);

	let _ = write!(
		Out,
		"pub const MESSAGE_KEY_COUNT:usize = {};\n\n",
		Message_Keys.len()
	);

	Out.push_str(
		"/// One upstream extension manifest NLS message.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Row {\n\tpub Extension:&'static str,\n\tpub Locale:&'static str,\n\tpub Key:&'static str,\n\tpub Message:&'static str,\n\tpub Comment:&'static str,\n}\n\n",
	);

	let mut Strings: Vec<String> = vec![String::new()];

	let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

	Seen.insert(String::new(), 0);

	let mut Extension: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Locale: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Key: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Message: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Comment: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	for Row in &Derived.Packages {
		Extension.push(Intern(&Row.Extension, &mut Strings, &mut Seen));

		Locale.push(Intern(&Row.Locale, &mut Strings, &mut Seen));

		Key.push(Intern(&Row.Key, &mut Strings, &mut Seen));

		Message.push(Intern(&Row.Message, &mut Strings, &mut Seen));

		Comment.push(Intern(&Row.Comment, &mut Strings, &mut Seen));
	}

	let Message_Key_Columns: Vec<u16> = Message_Keys
		.iter()
		.map(|Key| Intern(*Key, &mut Strings, &mut Seen))
		.collect();

	Out.push_str("/// The shared NLS string pool; index 0 is the empty string.\nconst STRINGS:&[&str] = &[\n");

	let Pool: Vec<String> =
		Strings.iter().map(|Value| Rust_String(Value)).collect();

	Push_Packed(&mut Out, &Pool);

	Out.push_str("];\n\n");

	for (Name, Values) in [
		("EXTENSION", &Extension),
		("LOCALE", &Locale),
		("KEY", &Key),
		("MESSAGE", &Message),
		("COMMENT", &Comment),
	] {
		let Tokens: Vec<String> =
			Values.iter().map(|Value| Value.to_string()).collect();

		let _ = write!(Out, "const {Name}:&[u16] = &[\n");

		Push_Packed(&mut Out, &Tokens);

		Out.push_str("];\n\n");
	}

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Out.push_str("const fn Build_Rows() -> [Row; KEY_COUNT] {\n\tlet mut Rows: [Row; KEY_COUNT] = [Row {\n\t\tExtension: \"\",\n\t\tLocale: \"\",\n\t\tKey: \"\",\n\t\tMessage: \"\",\n\t\tComment: \"\",\n\t}; KEY_COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < KEY_COUNT {\n\t\tRows[Index] = Row {\n\t\t\tExtension: Text(STRINGS, EXTENSION, Index),\n\t\t\tLocale: Text(STRINGS, LOCALE, Index),\n\t\t\tKey: Text(STRINGS, KEY, Index),\n\t\t\tMessage: Text(STRINGS, MESSAGE, Index),\n\t\t\tComment: Text(STRINGS, COMMENT, Index),\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n");

	Out.push_str("/// Every upstream extension manifest NLS message, sorted by extension, locale and key.\npub const ROWS:&[Row] = &Build_Rows();\n\n");

	Out.push_str(
		"/// One validated extension manifest NLS message key.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct Message_Key(pub &'static str);\n\nimpl Message_Key {\n\t/// The key text.\n\tpub fn As_Str(self) -> &'static str { self.0 }\n}\n\n",
	);

	let _ = writeln!(
		Out,
		"/// Packed column MESSAGE_KEY in sorted key order.\nconst MESSAGE_KEY:&[u16] = &["
	);

	Push_Column(&mut Out, &Message_Key_Columns);

	Out.push_str("];\n\n");

	let Message_Key_Count = Message_Keys.len();

	let _ = writeln!(
		Out,
		"const fn Build_Message_Keys() -> [&'static str; {Message_Key_Count}] {{\n\tlet mut Rows = [\"\"; {Message_Key_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Message_Key_Count} {{\n\t\tRows[Index] = STRINGS[MESSAGE_KEY[Index] as usize];\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Every distinct message key across the pinned extension bundles, sorted.\npub const MESSAGE_KEYS:&[&str] = &Build_Message_Keys();\n\n");

	Out.push_str(
		"/// The typed key for one key text, or `None` when no pinned bundle uses it.\npub fn Find_Message_Key(Text:&str) -> Option<Message_Key> {\n\tmatch MESSAGE_KEYS.binary_search(&Text) {\n\t\tOk(Index) => Some(Message_Key(MESSAGE_KEYS[Index])),\n\n\t\tErr(_) => None,\n\t}\n}\n\n",
	);

	Out.push_str(
		"/// The default-locale message for one extension directory and typed key.\npub fn Find_Default_Message(Extension:&str, Key: Message_Key) -> Option<&'static str> {\n\tROWS\n\t\t.iter()\n\t\t.find(|Each| Each.Extension == Extension && Each.Locale == \"default\" && Each.Key == Key.0)\n\t\t.map(|Each| Each.Message)\n}\n\n",
	);

	Out.push_str(
		"/// The message for one extension directory, locale (or `default`) and typed key.\npub fn Find_Package_Message(Extension:&str, Locale:&str, Key: Message_Key) -> Option<&'static str> {\n\tROWS\n\t\t.iter()\n\t\t.find(|Each| Each.Extension == Extension && Each.Locale == Locale && Each.Key == Key.0)\n\t\t.map(|Each| Each.Message)\n}\n",
	);

	Out
}


use super::Preamble::Fn as Preamble;
use super::Rust_String::Fn as Rust_String;
use super::Bundle_Counts::Fn as Bundle_Counts;
use super::Distinct_Message_Keys::Fn as Distinct_Message_Keys;
use super::Push_Column::Fn as Push_Column;
use super::Intern::Fn as Intern;
use super::Push_Packed::Fn as Push_Packed;
use super::Package_Schema::Const as PACKAGE_SCHEMA;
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
