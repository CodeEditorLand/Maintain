//! # CodegenIdentity::Identity::Vocabulary::Facts: read the canonical identifier facts
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Categories, String>`: read the store-backed Rest
//!   facts (`commands`, `menus`, `keybindings` from `Target/Knowledge.redb`
//!   through `Store::Contract::Command::Read`, `Store::Inventory::Menu::Read`
//!   and `Store::Inventory::Keybinding::Read`) and the typed Rest contribution
//!   rows (`Store::Upstream::Contribution::Read` over the same
//!   `Target/Knowledge.redb` store), validate the contribution schema, and
//!   return sorted, de-duplicated identifier strings per vocabulary.
//! - `LanguageID`: the canonical contributed language-id set from
//!   `Maintain.LanguageAssociations`
//!   (`::LanguageAssociations::Facts::Language_IDs(Root, &Contribution_Fact)`),
//!   which owns the `Element/Mountain/Configuration/LanguageAssociations.json`
//!   supplemental boundary and the contributed/AlwaysIDs split; this module
//!   reads the Rest contribution fact once and passes it to that owner, never
//!   re-reading the supplemental manifest or re-extracting the language set.
//! - `CommandID`: unique `ID` rows in the store `commands` table.
//! - `MenuCommandID`: unique plain `Command` tokens in the store `menus` table
//!   (ASCII alphanumerics, `_`, `.`, `:`, `/` or `-`); expression-valued rows
//!   captured from dynamic menu appends are not identifiers and are excluded.
//! - `MenuGroupID`: unique static `Group` tokens in the store `menus` table
//!   (tokens made of ASCII alphanumerics, `_`, `.`, `/` or `-`).
//! - `KeybindingCommandID`: unique `Command` rows in the store `keybindings`
//!   table.
//! - `ViewID` / `ViewContainerID`: unique `ID`s from the top-level contribution
//!   rows and every extension's `Views` / `ViewContainers` rows.
//! - `ConfigurationKey`: unique `Key`s from the top-level `ConfigurationKeys`
//!   rows plus every extension's `Configurations` rows.
//! - `ContextKey`: unique `ID`s from the top-level `ContextKeys` rows.
//! - `StatusBarCommandID`: command IDs in the store `commands` table under a
//!   status-bar prefix (`statusBar.`, `statusbar.`, `workbench.statusBar.`) or
//!   a `workbench.action.*statusbar*` command.
//! - Refuses a missing or malformed input as `Err(String)`; never substitutes
//!   an empty table for malformed input.
//!
//! ## Limits
//!
//! - Reads the shared store; language-id extraction and the authored
//!   supplemental language manifest stay with `Maintain.LanguageAssociations`.
//!   Rest owns the upstream scan.
//! - Does not extract identifiers from upstream TypeScript sources directly.

/// Relative path of the knowledge store holding the typed contribution rows.
pub const Contributions_Path: &str = "Target/Knowledge.redb";

/// Relative path of the shared redb knowledge store.
pub const Store_Path: &str = "Target/Knowledge.redb";

/// The expected Rest contribution schema tag.
pub const Contribution_Schema: &str = "Land.VSCodeContributions/1";

/// One row with a `Key` field.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct KeyRow {
	pub Key: String,
}

/// One row with an `ID` field.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct IDRow {
	pub ID: String,
}

/// One extension's contribution rows relevant to identifiers.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExtensionRow {
	pub Configurations: Vec<KeyRow>,

	pub Views: Vec<IDRow>,

	pub ViewContainers: Vec<IDRow>,

	pub Languages: Vec<IDRow>,
}

/// The Rest contribution fact projected to identifier rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ContributionFact {
	pub Schema: String,

	pub ConfigurationKeys: Vec<KeyRow>,

	pub Views: Vec<IDRow>,

	pub ViewContainers: Vec<IDRow>,

	pub ContextKeys: Vec<IDRow>,

	pub Extensions: Vec<ExtensionRow>,
}

/// Sorted, de-duplicated identifier strings per generated vocabulary.
#[derive(Clone, Debug, Default)]
pub struct Categories {
	pub CommandID: Vec<String>,

	pub MenuCommandID: Vec<String>,

	pub MenuGroupID: Vec<String>,

	pub KeybindingCommandID: Vec<String>,

	pub ViewID: Vec<String>,

	pub ViewContainerID: Vec<String>,

	pub LanguageID: Vec<String>,

	pub ConfigurationKey: Vec<String>,

	pub ContextKey: Vec<String>,

	pub StatusBarCommandID: Vec<String>,
}

/// True when `ID` is a status-bar command identifier.
pub fn Is_StatusBar(ID: &str) -> bool {
	ID.starts_with("statusBar.")
		|| ID.starts_with("statusbar.")
		|| ID.starts_with("workbench.statusBar.")
		|| (ID.starts_with("workbench.action.")
			&& ID.to_ascii_lowercase().contains("statusbar"))
}

/// True when `Group` is a static menu group token rather than an expression.
pub fn Is_Menu_Group(Group: &str) -> bool {
	!Group.is_empty()
		&& Group.chars().all(|Ch| {
			Ch.is_ascii_alphanumeric() || matches!(Ch, '_' | '.' | '/' | '-')
		})
}

/// True when `Command` is a plain menu command token rather than an expression.
pub fn Is_Menu_Command(Command: &str) -> bool {
	!Command.is_empty()
		&& Command.chars().all(|Ch| {
			Ch.is_ascii_alphanumeric()
				|| matches!(Ch, '_' | '.' | ':' | '/' | '-')
		})
}

/// Read every identifier input under `Root` and project the sorted
/// vocabularies.
pub fn Fn(Root: &Path) -> Result<Categories, String> {
	let Store = Root.join(Store_Path);

	let Commands = ::Generator::Fact::Read::Fn(
		&Store,
		"commands",
		Store::Contract::Command::Read,
	)
	.map_err(|Why| format!("identifier-vocabulary commands fact: {Why}"))?;

	let Menus = ::Generator::Fact::Read::Fn(
		&Store,
		"menus",
		Store::Inventory::Menu::Read,
	)
	.map_err(|Why| format!("identifier-vocabulary menus fact: {Why}"))?;

	let Keybindings = ::Generator::Fact::Read::Fn(
		&Store,
		"keybindings",
		Store::Inventory::Keybinding::Read,
	)
	.map_err(|Why| format!("identifier-vocabulary keybindings fact: {Why}"))?;

	let Contribution_Fact =
		Store::Upstream::Contribution::Read(&Root.join(Contributions_Path))
			.map_err(|Why| {
				format!(
					"identifier-vocabulary input {Contributions_Path} is missing or unreadable: {Why}; run `Rest Fact`"
				)
			})?;

	if Contribution_Fact.Schema != Contribution_Schema {
		return Err(format!(
			"identifier-vocabulary input {Contributions_Path} has schema `{}`, expected `{Contribution_Schema}`; run `Rest Fact`",
			Contribution_Fact.Schema
		));
	}

	let Language_ID_Set =
		::LanguageAssociations::Facts::Language_IDs(Root, &Contribution_Fact)
			.map_err(|Why| {
				format!("identifier-vocabulary language ids: {Why}")
			})?;

	let Contributions = ContributionFact {
		Schema: Contribution_Fact.Schema,

		ConfigurationKeys: Contribution_Fact
			.ConfigurationKeys
			.into_iter()
			.map(|Row| KeyRow { Key: Row.Key })
			.collect(),

		Views: Contribution_Fact
			.Views
			.into_iter()
			.map(|Row| IDRow { ID: Row.ID })
			.collect(),

		ViewContainers: Contribution_Fact
			.ViewContainers
			.into_iter()
			.map(|Row| IDRow { ID: Row.ID })
			.collect(),

		ContextKeys: Contribution_Fact
			.ContextKeys
			.into_iter()
			.map(|Row| IDRow { ID: Row.ID })
			.collect(),

		Extensions: Contribution_Fact
			.Extensions
			.into_iter()
			.map(|Each| {
				ExtensionRow {
					Configurations: Each
						.Configurations
						.into_iter()
						.map(|Row| KeyRow { Key: Row.Key })
						.collect(),

					Views: Each
						.Views
						.into_iter()
						.map(|Row| IDRow { ID: Row.ID })
						.collect(),

					ViewContainers: Each
						.ViewContainers
						.into_iter()
						.map(|Row| IDRow { ID: Row.ID })
						.collect(),

					Languages: Each
						.Languages
						.into_iter()
						.map(|Row| IDRow { ID: Row.ID })
						.collect(),
				}
			})
			.collect(),
	};

	let mut CommandID: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Commands {
		if !Row.ID.is_empty() {
			CommandID.insert(Row.ID.clone());
		}
	}

	let mut MenuCommandID: BBTreeSet<String> = BBTreeSet::new();

	let mut MenuGroupID: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Menus {
		let Command = Row.Command.trim();

		if Is_Menu_Command(Command) {
			MenuCommandID.insert(Command.to_string());
		}

		let Group = Row.Group.trim();

		if Is_Menu_Group(Group) {
			MenuGroupID.insert(Group.to_string());
		}
	}

	let mut KeybindingCommandID: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Keybindings {
		if !Row.Command.is_empty() {
			KeybindingCommandID.insert(Row.Command.clone());
		}
	}

	let mut ViewID: BBTreeSet<String> = BBTreeSet::new();

	let mut ViewContainerID: BBTreeSet<String> = BBTreeSet::new();

	let mut ConfigurationKey: BBTreeSet<String> = BBTreeSet::new();

	let mut ContextKey: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Contributions.Views {
		if !Row.ID.is_empty() {
			ViewID.insert(Row.ID.clone());
		}
	}

	for Row in &Contributions.ViewContainers {
		if !Row.ID.is_empty() {
			ViewContainerID.insert(Row.ID.clone());
		}
	}

	for Row in &Contributions.ConfigurationKeys {
		if !Row.Key.is_empty() {
			ConfigurationKey.insert(Row.Key.clone());
		}
	}

	for Row in &Contributions.ContextKeys {
		if !Row.ID.is_empty() {
			ContextKey.insert(Row.ID.clone());
		}
	}

	for Extension in &Contributions.Extensions {
		for Row in &Extension.Views {
			if !Row.ID.is_empty() {
				ViewID.insert(Row.ID.clone());
			}
		}

		for Row in &Extension.ViewContainers {
			if !Row.ID.is_empty() {
				ViewContainerID.insert(Row.ID.clone());
			}
		}

		for Row in &Extension.Configurations {
			if !Row.Key.is_empty() {
				ConfigurationKey.insert(Row.Key.clone());
			}
		}
	}

	let StatusBarCommandID: Vec<String> =
		CommandID.iter().filter(|Each| Is_StatusBar(Each)).cloned().collect();

	Ok(Categories {
		CommandID: CommandID.into_iter().collect(),
		MenuCommandID: MenuCommandID.into_iter().collect(),
		MenuGroupID: MenuGroupID.into_iter().collect(),
		KeybindingCommandID: KeybindingCommandID.into_iter().collect(),
		ViewID: ViewID.into_iter().collect(),
		ViewContainerID: ViewContainerID.into_iter().collect(),
		LanguageID: Language_ID_Set.Contributed,
		ConfigurationKey: ConfigurationKey.into_iter().collect(),
		ContextKey: ContextKey.into_iter().collect(),
		StatusBarCommandID,
	})
}

/// Validates one KeyRow row: Key is required.
pub fn Validate_KeyRow(Body: &KeyRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("CodegenIdentityKeyRow: Key is required"));
	}

	Ok(())
}

// Canonical CodegenIdentityKeyRow Container kind (`Body = KeyRow`).
Carrier::Define_Container_Kind!(
	KeyRowKind,
	"CodegenIdentityKeyRow",
	KeyRow,
	Columns = ["Key"],
	Validate = Validate_KeyRow
);

/// Canonical Container row for one KeyRow.
pub type KeyRowContainer = Carrier::Row<KeyRowKind>;

impl KeyRow {
	/// Wraps this KeyRow row as one canonical Container row.
	pub fn As_Container(&self) -> KeyRowContainer {
		KeyRowContainer::From_Body(
			format!("CodegenIdentityKeyRow:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one IDRow row: ID is required.
pub fn Validate_IDRow(Body: &IDRow) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("CodegenIdentityIDRow: ID is required"));
	}

	Ok(())
}

// Canonical CodegenIdentityIDRow Container kind (`Body = IDRow`).
Carrier::Define_Container_Kind!(
	IDRowKind,
	"CodegenIdentityIDRow",
	IDRow,
	Columns = ["ID"],
	Validate = Validate_IDRow
);

/// Canonical Container row for one IDRow.
pub type IDRowContainer = Carrier::Row<IDRowKind>;

impl IDRow {
	/// Wraps this IDRow row as one canonical Container row.
	pub fn As_Container(&self) -> IDRowContainer {
		IDRowContainer::From_Body(
			format!("CodegenIdentityIDRow:{}", self.ID),
			self.clone(),
		)
	}
}

// Canonical CodegenIdentityExtensionRow Container kind (`Body = ExtensionRow`).
Carrier::Define_Container_Kind!(
	ExtensionRowKind,
	"CodegenIdentityExtensionRow",
	ExtensionRow,
	Columns = ["Configurations", "Views", "ViewContainers", "Languages"]
);

/// Canonical Container row for one ExtensionRow.
pub type ExtensionRowContainer = Carrier::Row<ExtensionRowKind>;

impl ExtensionRow {
	/// Wraps this ExtensionRow row as one canonical Container row.
	pub fn As_Container(&self) -> ExtensionRowContainer {
		ExtensionRowContainer::From_Body(
			String::from("CodegenIdentityExtensionRow"),
			self.clone(),
		)
	}
}

/// Validates one ContributionFact row: Schema is required.
pub fn Validate_ContributionFact(
	Body: &ContributionFact,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"CodegenIdentityContributionFact: Schema is required",
		));
	}

	Ok(())
}

// Canonical CodegenIdentityContributionFact Container kind (`Body =
// ContributionFact`).
Carrier::Define_Container_Kind!(
	ContributionFactKind,
	"CodegenIdentityContributionFact",
	ContributionFact,
	Columns = [
		"Schema",
		"ConfigurationKeys",
		"Views",
		"ViewContainers",
		"ContextKeys",
		"Extensions"
	],
	Validate = Validate_ContributionFact
);

/// Canonical Container row for one ContributionFact.
pub type ContributionFactContainer = Carrier::Row<ContributionFactKind>;

impl ContributionFact {
	/// Wraps this ContributionFact row as one canonical Container row.
	pub fn As_Container(&self) -> ContributionFactContainer {
		ContributionFactContainer::From_Body(
			format!("CodegenIdentityContributionFact:{}", self.Schema),
			self.clone(),
		)
	}
}

// Canonical CodegenIdentityCategories Container kind (`Body = Categories`).
Carrier::Define_Container_Kind!(
	CategoriesKind,
	"CodegenIdentityCategories",
	Categories,
	Columns = [
		"CommandID",
		"MenuCommandID",
		"MenuGroupID",
		"KeybindingCommandID",
		"ViewID",
		"ViewContainerID",
		"LanguageID",
		"ConfigurationKey",
		"ContextKey",
		"StatusBarCommandID"
	]
);

/// Canonical Container row for one Categories.
pub type CategoriesContainer = Carrier::Row<CategoriesKind>;

impl Categories {
	/// Wraps this Categories row as one canonical Container row.
	pub fn As_Container(&self) -> CategoriesContainer {
		CategoriesContainer::From_Body(
			String::from("CodegenIdentityCategories"),
			self.clone(),
		)
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde::Deserialize;
