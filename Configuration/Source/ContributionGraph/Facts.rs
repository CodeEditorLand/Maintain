//! # ContributionGraph::Facts: read the canonical contribution inputs
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Result<InputFacts, String>`: reads the `commands`,
//!   `menus`, `keybindings` and `extensionpoints` rows from the typed
//!   `Target/Knowledge.redb` tables through `Build::Contract::Fact::Read::Fn`
//!   with the typed `Store` row readers, and the typed contribution aggregate
//!   (`Store::Upstream::Contribution`) published by
//!   `Rest::Fact::Upstream::Contribution`; returns the rows plus SHA-256
//!   digests of the canonical store row bytes.
//! - Refuses a missing store or a store without the contribution rows with
//!   `Err` naming it; never substitutes an empty table for an absent fact
//!   (mechanism: `Path::is_file` checks and the typed readers).
//!
//! ## Limits
//!
//! - Every input is a typed `Target/Knowledge.redb` table; no JSON fact file is
//!   read.

use std::path::Path;

use serde::Deserialize;

use serde_json::Value;

use super::Model::InputDigest;

/// The file-backed fact tables this domain reads: none; every contribution
/// input is a typed store table.
pub const FactPaths:&[(&str, &str)] = &[];

/// The store-backed fact tables this domain reads from `Target/Knowledge.redb`.
pub const Store_Tables:&[&str] =
	&["commands", "menus", "keybindings", "extensionpoints"];

/// One manifest menu entry.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestMenu {

	pub Menu:String,

	pub Command:String,

	pub When:String,

	pub Group:String,
}

/// One manifest keybinding entry.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestKeybinding {

	pub Command:String,

	pub Key:String,

	pub When:String,

	pub Platform:String,
}

/// One manifest configuration property.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestConfiguration {

	pub Key:String,

	pub Type:String,
}

/// One manifest view.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestView {

	pub ID:String,

	pub Container:String,

	pub Name:String,

	pub When:String,
}

/// One manifest view container.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestViewContainer {

	pub ID:String,

	pub Location:String,

	pub Title:String,
}

/// One manifest language.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestLanguage {

	pub ID:String,

	pub Aliases:Vec<String>,

	pub Extensions:Vec<String>,

	pub Filenames:Vec<String>,

	pub FilenamePatterns:Vec<String>,
}

/// One manifest grammar.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestGrammar {

	pub Language:String,

	pub ScopeName:String,

	pub Path:String,
}

/// One manifest theme.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestTheme {

	pub ID:String,

	pub Kind:String,

	pub Label:String,

	pub UITheme:String,

	pub Path:String,
}

/// One manifest `contributes` section count.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestSection {

	pub Name:String,

	pub Count:usize,
}

/// One built-in extension manifest's contribution declarations.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestExtension {

	pub ID:String,

	pub Directory:String,

	pub Version:String,

	pub Main:String,

	pub Browser:String,

	pub ActivationEvents:Vec<String>,

	/// Implicit activation events derived once by the Rest contribution
	/// generator from every `contributes.*` section that registers an
	/// upstream `activationEventsGenerator`.
	pub ImplicitActivationEvents:Vec<String>,

	/// Sorted union of declared events (with `onUri` rewritten) and
	/// `ImplicitActivationEvents`; the only activation input the graph joins.
	pub NormalizedActivationEvents:Vec<String>,

	pub ExtensionDependencies:Vec<String>,

	pub ExtensionPack:Vec<String>,

	pub EnabledAPIProposals:Vec<String>,

	pub Commands:Vec<String>,

	pub Menus:Vec<ManifestMenu>,

	pub Keybindings:Vec<ManifestKeybinding>,

	pub Configurations:Vec<ManifestConfiguration>,

	pub Views:Vec<ManifestView>,

	pub ViewContainers:Vec<ManifestViewContainer>,

	pub Languages:Vec<ManifestLanguage>,

	pub Grammars:Vec<ManifestGrammar>,

	pub Themes:Vec<ManifestTheme>,

	pub Sections:Vec<ManifestSection>,
}

/// One source-declared configuration key.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceConfigurationKey {

	pub Key:String,

	pub Type:String,

	pub Module:String,

	pub Line:u64,
}

/// One source-declared view.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceView {

	pub ID:String,

	pub Module:String,

	pub Line:u64,
}

/// One source-declared view container.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceViewContainer {

	pub ID:String,

	pub Module:String,

	pub Line:u64,
}

/// One source-declared context key.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceContextKey {

	pub ID:String,

	pub Module:String,

	pub Line:u64,

	pub References:usize,
}

/// One upstream API proposal declaration.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceAPIProposal {

	pub ID:String,

	pub Proposal:String,
}

/// One reachable workbench module.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SourceWorkbenchModule {

	pub Module:String,

	pub ReachableIn:Vec<String>,

	pub ImportedBy:Vec<String>,
}

/// The `Land.VSCodeContributions/1` fact object.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ContributionFact {

	pub Schema:String,

	pub Scanned:usize,

	pub Skipped:usize,

	pub SkippedDirectories:Vec<String>,

	pub Extensions:Vec<ManifestExtension>,

	pub ConfigurationKeys:Vec<SourceConfigurationKey>,

	pub Views:Vec<SourceView>,

	pub ViewContainers:Vec<SourceViewContainer>,

	pub ContextKeys:Vec<SourceContextKey>,

	pub APIProposals:Vec<SourceAPIProposal>,

	pub WorkbenchModules:Vec<SourceWorkbenchModule>,
}

/// Every canonical input row plus its digest.
pub struct InputFacts {

	pub Commands:Vec<Store::Contract::Command::Type>,

	pub Menus:Vec<Store::Inventory::Menu::Type>,

	pub Keybindings:Vec<Store::Inventory::Keybinding::Type>,

	pub ExtensionPoints:Vec<Store::Interface::ExtensionPoint::Type>,

	pub Contributions:ContributionFact,

	pub Inputs:Vec<InputDigest>,
}

/// SHA-256 hex of one file.
pub fn Digest_File(Path:&Path) -> Result<String, String> {

	let Bytes = std::fs::read(Path).map_err(|Why| {
		format!("contribution input {}: {Why}", Path.display())
	})?;

	Ok(Hosted::Digest::Bytes::Fn(&Bytes))
}

/// Canonical bytes of the store-backed contribution tables, for derivation
/// fingerprinting. The rows are read from `Target/Knowledge.redb`; the store
/// is the only home of these tables.
pub fn Store_Rows(Root:&Path) -> Result<Vec<(&'static str, Vec<u8>)>, String> {

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Commands = Store::Contract::Command::Read(&Store)
		.map_err(|Why| format!("contribution commands fact: {Why}"))?;

	let Menus = Store::Inventory::Menu::Read(&Store)
		.map_err(|Why| format!("contribution menus fact: {Why}"))?;

	let Keybindings = Store::Inventory::Keybinding::Read(&Store)
		.map_err(|Why| format!("contribution keybindings fact: {Why}"))?;

	let ExtensionPoints = Store::Interface::ExtensionPoint::Read(&Store)
		.map_err(|Why| format!("contribution extensionpoints fact: {Why}"))?;

	let mut Out:Vec<(&'static str, Vec<u8>)> = Vec::with_capacity(5);

	for (Name, Bytes) in [
		("commands", serde_json::to_vec(&Commands)),

		("menus", serde_json::to_vec(&Menus)),

		("keybindings", serde_json::to_vec(&Keybindings)),

		("extensionpoints", serde_json::to_vec(&ExtensionPoints)),
	] {
		Out.push((
			Name,

			Bytes.map_err(|Why| {
				format!("contribution {Name} fingerprint: {Why}")
			})?,
		));
	}

	let Contribution = Store::Upstream::Contribution::Value(&Store)
		.map_err(|Why| format!("contribution fact: {Why}"))?;

	Out.push((
		"contributions",

		serde_json::to_vec(&Contribution)
			.map_err(|Why| format!("contribution fact fingerprint: {Why}"))?,
	));

	Ok(Out)
}

/// Read all canonical contribution inputs under `Root`.
pub fn Fn(Root:&Path) -> Result<InputFacts, String> {

	for (_, Relative) in FactPaths {
		let Path = Root.join(Relative);

		if !Path.is_file() {
			return Err(format!(
				"contribution input {} is missing; run the Rest facts pass",

				Path.display()
			));
		}
	}

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store.is_file() {
		return Err(format!(
			"contribution fact store {} is missing; run the Rest facts pass",

			Store.display()
		));
	}

	let Commands = crate::Build::Contract::Fact::Read::Fn(
		&Store,

		"commands",

		Store::Contract::Command::Read,
	)
	.map_err(|Why| format!("contribution commands fact: {Why}"))?;

	let Menus = crate::Build::Contract::Fact::Read::Fn(
		&Store,

		"menus",

		Store::Inventory::Menu::Read,
	)
	.map_err(|Why| format!("contribution menus fact: {Why}"))?;

	let Keybindings = crate::Build::Contract::Fact::Read::Fn(
		&Store,

		"keybindings",

		Store::Inventory::Keybinding::Read,
	)
	.map_err(|Why| format!("contribution keybindings fact: {Why}"))?;

	let ExtensionPoints = crate::Build::Contract::Fact::Read::Fn(
		&Store,

		"extensionpoints",

		Store::Interface::ExtensionPoint::Read,
	)
	.map_err(|Why| format!("contribution extensionpoints fact: {Why}"))?;

	let Contribution_Fact = Store::Upstream::Contribution::Read(&Store)
		.map_err(|Why| format!("contribution fact: {Why}"))?;

	let Contributions = ContributionFact {
		Schema:Contribution_Fact.Schema,

		Scanned:Contribution_Fact.Scanned as usize,

		Skipped:Contribution_Fact.Skipped as usize,

		SkippedDirectories:Contribution_Fact.SkippedDirectories,

		Extensions:Contribution_Fact
			.Extensions
			.into_iter()
			.map(|Each| {
				ManifestExtension {
					ID:Each.ID,

					Directory:Each.Directory,

					Version:Each.Version,

					Main:Each.Main,

					Browser:Each.Browser,

					ActivationEvents:Each.ActivationEvents,

					ImplicitActivationEvents:Each.ImplicitActivationEvents,

					NormalizedActivationEvents:Each.NormalizedActivationEvents,

					ExtensionDependencies:Each.ExtensionDependencies,

					ExtensionPack:Each.ExtensionPack,

					EnabledAPIProposals:Each.EnabledAPIProposals,

					Commands:Each.Commands,

					Menus:Each
						.Menus
						.into_iter()
						.map(|Row| {
							ManifestMenu {
								Menu:Row.Menu,

								Command:Row.Command,

								When:Row.When,

								Group:Row.Group,
							}
						})
						.collect(),

					Keybindings:Each
						.Keybindings
						.into_iter()
						.map(|Row| {
							ManifestKeybinding {
								Command:Row.Command,

								Key:Row.Key,

								When:Row.When,

								Platform:Row.Platform,
							}
						})
						.collect(),

					Configurations:Each
						.Configurations
						.into_iter()
						.map(|Row| {
							ManifestConfiguration { Key:Row.Key, Type:Row.Type }
						})
						.collect(),

					Views:Each
						.Views
						.into_iter()
						.map(|Row| {
							ManifestView {
								ID:Row.ID,

								Container:Row.Container,

								Name:Row.Name,

								When:Row.When,
							}
						})
						.collect(),

					ViewContainers:Each
						.ViewContainers
						.into_iter()
						.map(|Row| {
							ManifestViewContainer {
								ID:Row.ID,

								Location:Row.Location,

								Title:Row.Title,
							}
						})
						.collect(),

					Languages:Each
						.Languages
						.into_iter()
						.map(|Row| {
							ManifestLanguage {
								ID:Row.ID,

								Aliases:Row.Aliases.unwrap_or_default(),

								Extensions:Row.Extensions.unwrap_or_default(),

								Filenames:Row.Filenames.unwrap_or_default(),

								FilenamePatterns:Row
									.FilenamePatterns
									.unwrap_or_default(),
							}
						})
						.collect(),

					Grammars:Each
						.Grammars
						.into_iter()
						.map(|Row| {
							ManifestGrammar {
								Language:Row.Language,

								ScopeName:Row.ScopeName,

								Path:Row.Path,
							}
						})
						.collect(),

					Themes:Each
						.Themes
						.into_iter()
						.map(|Row| {
							ManifestTheme {
								ID:Row.ID,

								Kind:Row.Kind,

								Label:Row.Label,

								UITheme:Row.UITheme,

								Path:Row.Path,
							}
						})
						.collect(),

					Sections:Each
						.Sections
						.into_iter()
						.map(|Row| {
							ManifestSection {
								Name:Row.Name,

								Count:Row.Count as usize,
							}
						})
						.collect(),
				}
			})
			.collect(),

		ConfigurationKeys:Contribution_Fact
			.ConfigurationKeys
			.into_iter()
			.map(|Row| {
				SourceConfigurationKey {
					Key:Row.Key,

					Type:Row.Type,

					Module:Row.Module,

					Line:Row.Line as u64,
				}
			})
			.collect(),

		Views:Contribution_Fact
			.Views
			.into_iter()
			.map(|Row| {
				SourceView {
					ID:Row.ID,

					Module:Row.Module,

					Line:Row.Line as u64,
				}
			})
			.collect(),

		ViewContainers:Contribution_Fact
			.ViewContainers
			.into_iter()
			.map(|Row| {
				SourceViewContainer {
					ID:Row.ID,

					Module:Row.Module,

					Line:Row.Line as u64,
				}
			})
			.collect(),

		ContextKeys:Contribution_Fact
			.ContextKeys
			.into_iter()
			.map(|Row| {
				SourceContextKey {
					ID:Row.ID,

					Module:Row.Module,

					Line:Row.Line as u64,

					References:Row.References as usize,
				}
			})
			.collect(),

		APIProposals:Contribution_Fact
			.APIProposals
			.into_iter()
			.map(|Row| SourceAPIProposal { ID:Row.ID, Proposal:Row.Proposal })
			.collect(),

		WorkbenchModules:Contribution_Fact
			.WorkbenchModules
			.into_iter()
			.map(|Row| {
				SourceWorkbenchModule {
					Module:Row.Module,

					ReachableIn:Row.ReachableIn,

					ImportedBy:Row.ImportedBy,
				}
			})
			.collect(),
	};

	// Single-source drift guard: a fact written before Rest normalized
	// implicit activation events would silently empty the graph's activation
	// table. Refuse it with the exact regeneration call instead.
	let Has_Commands =
		Contributions.Extensions.iter().any(|Each| !Each.Commands.is_empty());

	let Has_Normalized = Contributions
		.Extensions
		.iter()
		.any(|Each| !Each.NormalizedActivationEvents.is_empty());

	if Has_Commands && !Has_Normalized {
		return Err(String::from(
			"contribution fact has no NormalizedActivationEvents; rerun the Rest facts pass (`Rest Fact`) to publish the normalized contribution rows before deriving the contribution graph",
		));
	}

	let mut Inputs:Vec<InputDigest> = Vec::new();

	for (Name, Bytes) in Store_Rows(Root)? {
		Inputs.push(InputDigest {
			Path:format!("Target/Knowledge.redb#{Name}"),

			SHA256:Hosted::Digest::Bytes::Fn(&Bytes),
		});
	}

	Inputs.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok(InputFacts {
		Commands,
		Menus,
		Keybindings,
		ExtensionPoints,
		Contributions,
		Inputs,
	})
}
