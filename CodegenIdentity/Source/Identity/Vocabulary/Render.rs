//! # CodegenIdentity::Identity::Vocabulary::Render: render folded enums and redb rows
//!
//! ## Contract
//!
//! - `Variant(Raw) -> String`: deterministic PascalCase member name from one
//!   exact identifier string (non-alphanumerics split segments, a leading digit
//!   gets an `ID` prefix, `Self` gets an `ID` suffix, and canonical acronym
//!   casing through `Store::Build::Emit::Command_Registry::Acronym`).
//! - `Names(Raw_IDs) -> Vec<(String, String)>`: `(member, exact)` rows in
//!   sorted exact-string order; colliding members get a deterministic numeric
//!   suffix (`Name2`, `Name3`, ...).
//! - `Folded` / `Folds` / `Folded_Categories` / `Stored`: split the
//!   vocabularies into the ones that truly fold at compile time (`LanguageID`,
//!   consumed as constants) and the runtime-data vocabularies published into
//!   redb.
//! - `Rows(Input) -> Vec<Store::Derived::Row::DerivedRowType>`: one typed
//!   `IdentifierVocabulary` row per stored identifier, keyed
//!   `<Vocabulary>/<ExactIdentifier>`, with `Vocabulary`, `Identifier`,
//!   `Member` and `Ordinal` columns, provenance and the canonical input digest,
//!   sorted by key so the rows compare equal to a store read.
//! - `Digest(Input) -> String`: SHA-256 over the canonical identifier input.
//! - `Rust::Fn(Input) -> String`: one Rust module with the typed `Vocabulary`
//!   enum, the re-exported `Entry`/`View` read model and one folded enum with
//!   `All`, `As_Str` and `Parse` (`LanguageID`); no file-level `use` block.
//! - `ContextKey_Rust::Fn(Input) -> String`: the compact Rust typed accessor
//!   over the `ContextKey` vocabulary rows
//!   (`Store::Derived::IdentifierVocabulary`) with `All(Store)` and
//!   `Contains(Store, ID)`, emitted through `Hosted::Code::Pretty`; no
//!   generated key table is emitted.
//! - `ContextKey_TypeScript::Fn(Input) -> String`: the matching TypeScript
//!   catalog (count, sorted `ContextKeys` table and `ContainsContextKey` binary
//!   search) for the browser/test boundary that cannot read redb; both
//!   projections derive from the same `ContextKey` input (`Facts::Fn`).
//! - Deterministic: the same categories yield identical text and rows; no
//!   timestamps.
//! - `ContextKey` lives in `Store::Derived::Kind::Enum::IdentifierVocabulary`
//!   rows (`Vocabulary = ContextKey` with `Identifier`, `Member` and `Ordinal`
//!   columns) published to `Target/Knowledge.redb` by `Publish::Fn`; the Rust
//!   module emits only the bounded typed accessor over
//!   `Common::Vocabulary::View::Fn` and no key table. `ContextKey.ts` keeps the
//!   generated catalog for TypeScript consumers that cannot read redb; both
//!   derive from the same upstream contribution facts (`Facts::Fn` reads
//!   `Target/Knowledge.redb`, never a hand-maintained key list).
//!   `Element/Common/tests/ContextKey.test.ts` verifies the TypeScript catalog
//!   (count, uniqueness, sorted order, exact binary search including the
//!   trailing-space key) and `Maintain` `Shape_Exhaustiveness` verifies every
//!   derived `ContextKey` row resolves to a `SurfaceDescriptor` row.
//!
//! ## Limits
//!
//! - Does not write the module or the store; `Vocabulary::Emit` owns both
//!   through `Generator::Codegen::Engine::Emit::Write` and `Publish::Fn`.
//! - Emits TypeScript only for the `ContextKey` catalog; the other identifier
//!   vocabularies are consumed through the typed Rust/store surface only.

/// One vocabulary passed to the renderers.
pub struct Category<'a> {
	pub Type_Name: &'static str,

	pub Label: &'static str,

	pub Rows: &'a [String],
}

/// Every vocabulary in generated order.
pub fn Categories(Input: &Facts::Categories) -> Vec<Category<'_>> {
	vec![
		Category {
			Type_Name: "CommandID",

			Label: "command",

			Rows: &Input.CommandID,
		},
		Category {
			Type_Name: "MenuCommandID",

			Label: "menu command",

			Rows: &Input.MenuCommandID,
		},
		Category {
			Type_Name: "MenuGroupID",

			Label: "menu group",

			Rows: &Input.MenuGroupID,
		},
		Category {
			Type_Name: "KeybindingCommandID",

			Label: "keybinding command",

			Rows: &Input.KeybindingCommandID,
		},
		Category { Type_Name: "ViewID", Label: "view", Rows: &Input.ViewID },
		Category {
			Type_Name: "ViewContainerID",

			Label: "view container",

			Rows: &Input.ViewContainerID,
		},
		Category {
			Type_Name: "LanguageID",

			Label: "language",

			Rows: &Input.LanguageID,
		},
		Category {
			Type_Name: "ConfigurationKey",

			Label: "configuration key",

			Rows: &Input.ConfigurationKey,
		},
		Category {
			Type_Name: "ContextKey",

			Label: "context key",

			Rows: &Input.ContextKey,
		},
		Category {
			Type_Name: "StatusBarCommandID",

			Label: "status-bar command",

			Rows: &Input.StatusBarCommandID,
		},
	]
}

/// The vocabularies that truly fold at compile time: their variants are
/// consumed as constants in `const` context, so they stay generated enums.
pub const Folded: &[&str] = &["LanguageID"];

/// True when one vocabulary name stays a compile-time enum.
pub fn Folds(Type_Name: &str) -> bool { Folded.contains(&Type_Name) }

/// The compile-time folded vocabularies in generated order.
pub fn Folded_Categories(Input: &Facts::Categories) -> Vec<Category<'_>> {
	Categories(Input).into_iter().filter(|Each| Folds(Each.Type_Name)).collect()
}

/// The store-backed vocabularies in generated order.
pub fn Stored(Input: &Facts::Categories) -> Vec<Category<'_>> {
	Categories(Input)
		.into_iter()
		.filter(|Each| !Folds(Each.Type_Name))
		.collect()
}

/// Deterministic member name from one exact identifier string with canonical
/// acronym casing.
pub fn Variant(Raw: &str) -> String {
	let mut Name = String::new();

	for Segment in Raw.split(|Ch: char| !Ch.is_ascii_alphanumeric()) {
		if Segment.is_empty() {
			continue;
		}

		let mut Chars = Segment.chars();

		if let Some(First) = Chars.next() {
			Name.push(First.to_ascii_uppercase());

			for Rest in Chars {
				Name.push(Rest);
			}
		}
	}

	if Name.is_empty() {
		return String::from("Unnamed");
	}

	if Name.as_bytes()[0].is_ascii_digit() {
		Name.insert_str(0, "ID");
	}

	if Name == "Self" {
		Name.push_str("ID");
	}

	Acronym::Normalize(&Name)
}

/// `(member, exact)` rows with deterministic collision suffixes.
pub fn Names(Raw_IDs: &[String]) -> Vec<(String, String)> {
	let mut Used: BBTreeSet<String> = BBTreeSet::new();

	let mut Out: Vec<(String, String)> = Vec::new();

	for Raw in Raw_IDs {
		let Base = Variant(Raw);

		let mut Name = Base.clone();

		let mut Suffix = 2usize;

		while Used.contains(&Name) {
			Name = format!("{Base}{Suffix}");

			Suffix += 1;
		}

		Used.insert(Name.clone());

		Out.push((Name, Raw.clone()));
	}

	Out
}

/// Canonical, length-prefixed text of every identifier input.
pub fn Canonical(Input: &Facts::Categories) -> String {
	let mut Out = String::new();

	for Each in Categories(Input) {
		Out.push_str(Each.Type_Name);

		Out.push('\n');

		Out.push_str(&Each.Rows.len().to_string());

		Out.push('\n');

		for Raw in Each.Rows {
			Out.push_str(&Raw.len().to_string());

			Out.push(':');

			Out.push_str(Raw);

			Out.push('\n');
		}
	}

	Out
}

/// SHA-256 digest of the canonical identifier input.
pub fn Digest(Input: &Facts::Categories) -> String {
	Hosted::Digest::Bytes::Fn(Canonical(Input).as_bytes())
}

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	)
}

fn Unsigned(Name: &str, Value: usize) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	)
}

/// Build the typed store-backed identifier rows, sorted by row key.
pub fn Rows(
	Input: &Facts::Categories,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Source_Digest = Digest(Input);

	let Categories = Stored(Input);

	// Each stored vocabulary's member naming and row projection are
	// independent; render the categories concurrently on the shared Maintain
	// pool and fold in category order before the stable key sort.
	let Per_Category: Vec<Vec<Store::Derived::Row::DerivedRowType>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Categories, |Each| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				Category_Rows(Each, &Source_Digest),
			)
		})
		.unwrap_or_else(|_| {
			Categories
				.iter()
				.map(|Each| Category_Rows(Each, &Source_Digest))
				.collect()
		});

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Rows in Per_Category {
		Out.extend(Rows);
	}

	Out.sort_by(|A, B| A.Key.cmp(&B.Key));

	Out
}

/// Project one stored vocabulary category into its typed rows.
fn Category_Rows(
	Each: &Category<'_>,

	Source_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let mut Rows: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for (Ordinal, (Member, Raw)) in Names(Each.Rows).into_iter().enumerate() {
		Rows.push(Store::Derived::Row::DerivedRowType::From_Slots(
			Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary,
			format!("{}/{}", Each.Type_Name, Raw),
			vec![
				Text("Vocabulary", Each.Type_Name),
				Text("Identifier", &Raw),
				Text("Member", &Member),
				Unsigned("Ordinal", Ordinal),
			],
			Constants::Provenance.to_string(),
			Source_Digest.to_string(),
		));
	}

	Rows
}

/// Rust module rendering.
pub mod Rust {
	/// Render the folded identifier enums and the typed vocabulary surface.
	pub fn Fn(Input: &Facts::Categories) -> String {
		let mut Out = String::from(
			"//! # IdentifierVocabulary: generated typed identifier vocabularies for VS Code facts\n//!\n//! `LanguageID` is the only vocabulary that truly folds at compile time; its\n//! variants are consumed as constants. Every other vocabulary is published as\n//! typed `Target/Knowledge.redb` rows under\n//! `Derived::Kind::Enum::IdentifierVocabulary` and read through\n//! `Common::Generated::IdentifierVocabulary::{Entry, View}`. Projected from\n//! `Target/Knowledge.redb` (`commands`, `menus`, `keybindings` and\n//! `Upstream::Contribution*` rows) and\n//! `Element/Mountain/Configuration/LanguageAssociations.json` by\n//! `Maintain Codegen Identity`. Do not edit by hand.\n\n",
		);

		super::Rust_Vocabulary(&mut Out, Input);

		for Each in super::Folded_Categories(Input) {
			super::Rust_Section(&mut Out, &Each);
		}

		Out.push_str("/// One typed identifier row and the BBTreeMap read model over the stored\n/// rows.\npub use crate::Vocabulary::{Entry::Entry, View::View};\n");

		Out
	}

	use super::super::Facts;
}

/// Render the compact Rust context-key accessor over the store-backed rows.
///
/// Typed store view accessor; see the module `Contract` section.
pub fn ContextKey_Rust(_Input: &Facts::Categories) -> String {
	let Header = "//! # ContextKey: typed accessor over the store-backed context-key catalog\n//!\n//! The declared context keys are `Store::Derived::Kind::IdentifierVocabulary`\n//! rows with `Vocabulary = ContextKey`, published to `Target/Knowledge.redb`\n//! by `Maintain Codegen Identity`; consume them through the typed\n//! `Common::Vocabulary::View` BBTreeMap view (`All`/`Contains`). No generated\n//! key table is emitted.\n//!\n//! ## Contract\n//!\n//! - `All(Store) -> Result<Vec<String>, String>` returns every exact key id in\n//!   sorted order.\n//! - `Contains(Store, ID) -> Result<bool, String>` matches the exact id.\n//!\n//! ## Limits\n//!\n//! - A missing or unreadable store is refused; an absent vocabulary kind reads\n//!   as an empty view through `Common::Vocabulary::View`.\n//!\n//! Do not edit by hand.";

	let Tokens = quote! {
		/// Every declared context key id, sorted by exact string.
		pub fn All(Store: &Path) -> Result<Vec<String>, String> {
			let Catalog = View::Fn(Store)?;

			Ok(Catalog
				.Identifiers(Vocabulary::ContextKey)
				.into_iter()
				.map(|Each| Each.to_string())
				.collect())
		}

		/// Whether pinned upstream VS Code declares the context key id.
		pub fn Contains(Store: &Path, ID: &str) -> Result<bool, String> {
			let Catalog = View::Fn(Store)?;

			Ok(Catalog.Lookup(Vocabulary::ContextKey, ID).is_some())
		}

		use std::path::Path;

		use crate::Generated::IdentifierVocabulary::{View, Vocabulary};
	};

	Hosted::Code::Pretty::Fn(Tokens, Header)
}

/// Render the shared TypeScript context-key catalog.
///
/// Typed atom-set projection; see the module `Contract` section.
pub fn ContextKey_TypeScript(Input: &Facts::Categories) -> String {
	let mut Keys: Vec<&str> =
		Input.ContextKey.iter().map(String::as_str).collect();

	Keys.sort_unstable();

	let mut Out = String::from(
		"/**\n * # ContextKey: generated shared context-key catalog for pinned upstream VS Code\n *\n * One sorted table of every context key declared by pinned upstream VS Code\n * (`new RawContextKey('id', ...)`), projected from `Target/Knowledge.redb`\n * `Upstream.ContributionContextKey` rows by `Maintain Codegen Identity`.\n * Do not edit by hand.\n */\n\n",
	);

	let _ = write!(
		Out,
		"export const ContextKeyCount = {} as const;\n\n",
		Keys.len()
	);

	Out.push_str("export const ContextKeys: readonly string[] = [\n");

	let Lines: Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(&Keys, |Raw| {
		Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(format!(
			"\t{},\n",
			serde_json::to_string(Raw).unwrap_or_else(|_| String::from("\"\""))
		))
	})
	.unwrap_or_else(|_| {
		Keys.iter()
			.map(|Raw| {
				format!(
					"\t{},\n",
					serde_json::to_string(Raw)
						.unwrap_or_else(|_| String::from("\"\""))
				)
			})
			.collect()
	});

	for Line in Lines {
		Out.push_str(&Line);
	}

	Out.push_str("];\n\n/** Whether pinned upstream VS Code declares the context key id. */\nexport function ContainsContextKey(ID: string): boolean {\n\tlet Low = 0;\n\tlet High = ContextKeys.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Value = ContextKeys[Middle];\n\t\tif (Value === undefined) return false;\n\t\tif (Value === ID) return true;\n\t\tif (Value < ID) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn false;\n}\n");

	Out
}

/// The typed `Vocabulary` enum, its accessors and the read-model re-export.
fn Rust_Vocabulary(Out: &mut String, Input: &Facts::Categories) {
	let Stored = Stored(Input);

	Out.push_str("/// One store-backed identifier vocabulary whose rows live in redb.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub enum Vocabulary {\n");

	for Each in &Stored {
		let _ = write!(
			Out,
			"\t/// `{}`: {} identifiers.\n\t{},\n",
			Each.Type_Name, Each.Label, Each.Type_Name
		);
	}

	Out.push_str("}\n\nimpl Vocabulary {\n\t/// Every store-backed vocabulary, in generated order.\n\tpub const All:&[Vocabulary] = &[\n");

	for Each in &Stored {
		let _ = write!(Out, "\t\tVocabulary::{},\n", Each.Type_Name);
	}

	Out.push_str("\t];\n\n\t/// The vocabulary's stable name and redb row-key prefix.\n\tpub const fn Name(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in &Stored {
		let _ = write!(
			Out,
			"\t\t\tVocabulary::{} => \"{}\",\n",
			Each.Type_Name, Each.Type_Name
		);
	}

	Out.push_str("\t\t}\n\t}\n\n\t/// The vocabulary's human-readable label.\n\tpub const fn Label(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in &Stored {
		let _ = write!(
			Out,
			"\t\t\tVocabulary::{} => \"{}\",\n",
			Each.Type_Name, Each.Label
		);
	}

	Out.push_str("\t\t}\n\t}\n\n\t/// Resolve a vocabulary by its stable name; `None` when unknown.\n\tpub fn Parse(Value:&str) -> Option<Vocabulary> {\n\t\tSelf::All.iter().copied().find(|Each| Each.Name() == Value)\n\t}\n}\n\n");
}

/// One folded Rust enum, its `All` table and exact-string accessors.
fn Rust_Section(Out: &mut String, Each: &Category<'_>) {
	let Type_Name = Each.Type_Name;

	let Label = Each.Label;

	let _ = write!(
		Out,
		"/// One typed {Label} identifier from the generated vocabulary.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub enum {Type_Name} {{\n"
	);

	for (Name, Raw) in Names(Each.Rows) {
		let _ = write!(Out, "\t/// `{Raw}`\n\t{Name},\n");
	}

	Out.push_str("}\n\nimpl ");

	Out.push_str(Type_Name);

	Out.push_str(" {\n\t/// Every generated ");

	Out.push_str(Label);

	Out.push_str(
		" identifier, sorted by its exact string.\n\tpub const All:&[",
	);

	Out.push_str(Type_Name);

	Out.push_str("] = &[\n");

	for (Name, _) in Names(Each.Rows) {
		let _ = write!(Out, "\t\t{Type_Name}::{Name},\n");
	}

	Out.push_str("\t];\n\n\t/// The exact ");

	Out.push_str(Label);

	Out.push_str(" identifier string.\n\tpub const fn As_Str(self) -> &'static str {\n\t\tmatch self {\n");

	for (Name, Raw) in Names(Each.Rows) {
		let _ = write!(Out, "\t\t\t{Type_Name}::{Name} => {Raw:?},\n");
	}

	Out.push_str("\t\t}\n\t}\n\n\t/// Resolve an exact ");

	Out.push_str(Label);

	Out.push_str(" identifier string; `None` when unknown.\n\tpub fn Parse(Value:&str) -> Option<");

	Out.push_str(Type_Name);

	Out.push_str("> {\n\t\tSelf::All\n\t\t\t.binary_search_by(|Each| Each.As_Str().cmp(Value))\n\t\t\t.ok()\n\t\t\t.map(|Index| Self::All[Index])\n\t}\n}\n\n");
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Folded_And_Stored_Partition() {
		let Input = Facts::Categories {
			LanguageID: vec!["json".to_string(), "rust".to_string()],

			CommandID: vec!["editor.action.format".to_string()],

			..Facts::Categories::default()
		};

		let Folded_Rows = Folded_Categories(&Input);

		assert!(!Folded_Rows.is_empty());

		assert!(Folded_Rows.iter().all(|Each| Each.Type_Name == "LanguageID"));

		let Stored = Stored(&Input);

		assert!(!Stored.is_empty());

		assert!(Stored.iter().all(|Each| Each.Type_Name != "LanguageID"));

		assert!(
			Stored.iter().any(|Each| Each.Type_Name == "CommandID"),
			"stored rows cover the non-folded categories"
		);
	}

	#[test]
	fn Rows_Are_Typed_Sorted_And_Unique() {
		let Input = Facts::Categories {
			CommandID: vec![
				"workbench.action.openSettings".to_string(),
				"editor.action.format".to_string(),
			],

			LanguageID: vec!["rust".to_string()],

			..Facts::Categories::default()
		};

		let Rows = Rows(&Input);

		assert!(!Rows.is_empty());

		assert!(Rows.windows(2).all(|Pair| Pair[0].Key < Pair[1].Key));

		assert!(
			Rows.iter().all(|Each| {
				Each.Kind == Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary
			})
		);

		assert!(
			Rows.iter().all(|Each| Each.Provenance == Constants::Provenance)
		);

		assert!(Rows.iter().all(|Each| Each.Source_Digest.len() == 64));

		assert!(Rows.iter().all(|Each| Each.Validate().is_ok()));

		let Keys: BBTreeSet<&str> =
			Rows.iter().map(|Each| Each.Key.as_str()).collect();

		assert_eq!(Keys.len(), Rows.len());
	}

	#[test]
	fn Rust_Keeps_Only_Folded_Enum_And_Vocabulary_Surface() {
		let Input = Facts::Categories {
			CommandID: vec!["editor.action.format".to_string()],

			LanguageID: vec!["rust".to_string()],

			..Facts::Categories::default()
		};

		let Text = Rust::Fn(&Input);

		assert!(Text.contains("pub enum LanguageID {"));

		assert!(Text.contains("pub enum Vocabulary {"));

		assert!(!Text.contains("pub enum CommandID {"));

		assert!(Text.ends_with(
			"pub use crate::Vocabulary::{Entry::Entry, View::View};\n"
		));
	}

	#[test]
	fn ContextKey_Catalog_Is_Sorted_And_Shared() {
		let Input = Facts::Categories {
			ContextKey: vec![
				"zeta".to_string(),
				"alpha".to_string(),
				"alpha ".to_string(),
			],

			..Facts::Categories::default()
		};

		let Rust_Text = ContextKey_Rust(&Input);

		let TypeScript_Text = ContextKey_TypeScript(&Input);

		assert!(Rust_Text.contains("pub fn All"));

		assert!(Rust_Text.contains("pub fn Contains"));

		assert!(Rust_Text.contains("Vocabulary::ContextKey"));

		assert!(Rust_Text.contains("View::Fn(Store)"));

		assert!(!Rust_Text.contains("CONTEXT_KEYS"));

		assert!(
			TypeScript_Text
				.contains("export const ContextKeyCount = 3 as const;")
		);

		assert!(TypeScript_Text.contains(
			"export function ContainsContextKey(ID: string): boolean"
		));

		assert!(
			TypeScript_Text
				.contains("\t\"alpha\",\n\t\"alpha \",\n\t\"zeta\",\n")
		);
	}

	#[test]
	fn Variant_Uses_Canonical_Acronyms() {
		for (Raw, Expected) in [
			("json", "JSON"),
			("jsonc", "JSONC"),
			("yaml", "YAML"),
			("toml", "TOML"),
			("css", "CSS"),
			("html", "HTML"),
			("xml", "XML"),
			("sql", "SQL"),
			("jsonl", "Jsonl"),
			("javascript", "Javascript"),
		] {
			assert_eq!(Variant(Raw), Expected, "Variant({Raw})");
		}

		let Input = Facts::Categories {
			LanguageID: vec![
				"json".to_string(),
				"jsonc".to_string(),
				"yaml".to_string(),
				"toml".to_string(),
				"css".to_string(),
				"html".to_string(),
				"xml".to_string(),
				"sql".to_string(),
			],

			..Facts::Categories::default()
		};

		let Text = Rust::Fn(&Input);

		for (Raw, Member) in [
			("json", "JSON"),
			("jsonc", "JSONC"),
			("yaml", "YAML"),
			("toml", "TOML"),
			("css", "CSS"),
			("html", "HTML"),
			("xml", "XML"),
			("sql", "SQL"),
		] {
			assert!(Text.contains(&format!("\t{Member},\n")), "enum {Member}");

			assert!(
				Text.contains(&format!("LanguageID::{Member} => {Raw:?},\n")),
				"As_Str {Member} -> {Raw}"
			);

			assert!(
				Text.contains(&format!("\t\tLanguageID::{Member},\n")),
				"All {Member}"
			);
		}
	}
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeSet;

use quote::quote;
use Store::Build::Emit::Command_Registry::Acronym;

use super::{Constants, Facts};
