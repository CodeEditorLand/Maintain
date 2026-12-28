//! # ContributionGraph::Facts: read the canonical contribution inputs
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Result<InputFacts, String>`: reads `commands`, `menus`,
//!   `keybindings` and `extensionpoints` through
//!   `Build::Contract::Fact::Read::Fn` with the typed `Store` row readers, and
//!   the one object table `contributions.json` written by
//!   `Rest::Fact::Upstream::Contribution`; returns the rows plus SHA-256 input
//!   digests.
//! - Refuses a missing fact file with `Err` naming it; never substitutes an
//!   empty table for an absent fact (mechanism: `Path::is_file` check).
//!
//! ## Limits
//!
//! - `contributions.json` is an object, not a row array, so it is parsed
//!   directly after the same path check; all row tables use the canonical typed
//!   reader.

use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use super::Model::InputDigest;

/// The fact tables this domain reads, relative to the Land root.
pub const FactPaths:&[(&str, &str)] = &[
	("commands", "Element/Rest/Generated/Fact/commands.json"),
	("menus", "Element/Rest/Generated/Fact/menus.json"),
	("keybindings", "Element/Rest/Generated/Fact/keybindings.json"),
	("extensionpoints", "Element/Rest/Generated/Fact/extensionpoints.json"),
	("contributions", "Element/Rest/Generated/Fact/contributions.json"),
];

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

	let Store = Root.join("Target").join("Knowledge.redb");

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

	let Contribution_Path =
		Root.join("Element/Rest/Generated/Fact/contributions.json");

	let Contribution_Text = std::fs::read_to_string(&Contribution_Path)
		.map_err(|Why| {
			format!("contribution fact {}: {Why}", Contribution_Path.display())
		})?;

	let Contributions:ContributionFact =
		serde_json::from_str(&Contribution_Text).map_err(|Why| {
			format!("contribution fact {}: {Why}", Contribution_Path.display())
		})?;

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
		return Err(format!(
			"contribution fact {} has no NormalizedActivationEvents; rerun the Rest facts pass (`Rest Fact`) to regenerate it before deriving the contribution graph",
			Contribution_Path.display()
		));
	}

	let mut Inputs:Vec<InputDigest> = Vec::new();

	for (_, Relative) in FactPaths {
		Inputs.push(InputDigest {
			Path:(*Relative).to_string(),
			SHA256:Digest_File(&Root.join(Relative))?,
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
