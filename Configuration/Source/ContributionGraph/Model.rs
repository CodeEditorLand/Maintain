//! # ContributionGraph::Model: the typed contribution graph
//!
//! ## Contract
//!
//! - Every node carries its canonical `ID`, owning module/source, per-profile
//!   `LiveProfiles` count and `Orphan` flag; every edge is a `From -> To`
//!   relation with a `Kind`.
//! - `Graph` serializes deterministically; `Digest` is the SHA-256 of the
//!   canonical JSON with `Digest` cleared.
//!
//! ## Limits
//!
//! - Field names are the serialized names; the schema is versioned by `Schema`
//!   (`Land.ContributionGraph/1`).

use serde::{Deserialize, Serialize};

/// One profile's liveness counts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileLiveness {

	pub Profile:String,

	pub Shell:String,

	pub Workbench:String,

	pub ExtensionHost:String,

	pub Product:String,

	pub Variant:String,

	pub Features:Vec<String>,

	pub ReachableSides:Vec<String>,

	pub LiveEntries:Vec<String>,

	pub LiveCommands:usize,

	pub LiveMenus:usize,

	pub LiveKeybindings:usize,

	pub LiveConfigurations:usize,

	pub LiveViews:usize,

	pub LiveViewContainers:usize,

	pub LiveContextKeys:usize,

	pub LiveAPIProposals:usize,

	pub LiveActivationEvents:usize,

	pub LiveExtensionDependencies:usize,

	pub LiveLanguages:usize,

	pub LiveGrammars:usize,

	pub LiveThemes:usize,

	pub LiveExtensions:usize,

	pub LiveModules:usize,

	pub LiveExtensionPoints:usize,
}

/// One structured finding included in the report and projections.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphFinding {

	pub Severity:String,

	pub Code:String,

	pub Message:String,

	pub Subject:Option<String>,
}

/// One gate expression documented in the report and projections.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GateDefinition {

	pub Kind:String,

	pub Expression:String,
}

/// One direct input's SHA-256.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputDigest {

	pub Path:String,

	pub SHA256:String,
}

/// One contribution node that no static edge consumes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Orphan {

	pub Kind:String,

	pub ID:String,

	pub Reason:String,
}

/// One conservative prune candidate with its confidence.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PruneCandidate {

	pub Kind:String,

	pub ID:String,

	pub Reason:String,

	pub Confidence:String,
}

/// One graph edge.
#[derive(
	Clone,
	Debug,
	Default,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Serialize,
	Deserialize,
)]
#[serde(default)]
pub struct Edge {
	pub From:String,
	pub To:String,
	pub Kind:String,
}

/// One registered command.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CommandNode {
	pub ID:String,
	pub Side:String,
	pub Owners:Vec<String>,
	pub Modules:Vec<String>,
	pub MenuRefs:usize,
	pub KeybindingRefs:usize,
	pub ActivationRefs:usize,
	pub ExtensionRefs:usize,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One menu entry.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuNode {
	pub ID:String,
	pub Command:String,
	pub Menu:String,
	pub When:String,
	pub Group:String,
	pub Module:String,
	pub Line:u64,
	pub Source:String,
	pub CommandKnown:bool,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One keybinding rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeybindingNode {
	pub ID:String,
	pub Command:String,
	pub Key:String,
	pub When:String,
	pub Platform:String,
	pub Module:String,
	pub Line:u64,
	pub Source:String,
	pub CommandKnown:bool,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One extension point registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionPointNode {
	pub ID:String,
	pub Owner:String,
	pub Module:String,
	pub Line:u64,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One configuration key (manifest or source declared).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigurationNode {
	pub Key:String,
	pub Type:String,
	pub Source:String,
	pub Module:String,
	pub Line:u64,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One view.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewNode {
	pub ID:String,
	pub Container:String,
	pub Name:String,
	pub When:String,
	pub Source:String,
	pub Module:String,
	pub Line:u64,
	pub ContainerKnown:bool,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One view container.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewContainerNode {
	pub ID:String,
	pub Location:String,
	pub Title:String,
	pub Source:String,
	pub Module:String,
	pub Line:u64,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One context key declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextKeyNode {
	pub ID:String,
	pub Module:String,
	pub Line:u64,
	pub Referenced:bool,
	pub References:usize,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One API proposal and the built-in extensions that enable it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct APIProposalNode {
	pub ID:String,
	pub Proposal:String,
	pub EnabledBy:Vec<String>,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One activation event edge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ActivationEventNode {
	pub ID:String,
	pub Event:String,
	pub Extension:String,
	pub Declared:bool,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One extension dependency or pack edge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionDependencyNode {
	pub ID:String,
	pub From:String,
	pub To:String,
	pub Kind:String,
	pub Resolved:bool,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One language contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguageNode {
	pub ID:String,
	pub Owners:Vec<String>,
	pub FileExtensions:Vec<String>,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One grammar contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GrammarNode {
	pub ID:String,
	pub Language:String,
	pub ScopeName:String,
	pub Path:String,
	pub Owner:String,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One theme/icon-theme contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeNode {
	pub ID:String,
	pub Kind:String,
	pub Label:String,
	pub UITheme:String,
	pub Path:String,
	pub Owner:String,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// One built-in extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionNode {
	pub ID:String,
	pub Directory:String,
	pub Version:String,
	pub Main:String,
	pub Browser:String,
	pub LiveProfiles:usize,
}

/// One workbench module in the reachable import graph.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleNode {
	pub Module:String,
	pub ReachableIn:Vec<String>,
	pub ImportedBy:Vec<String>,
	pub FactRefs:usize,
	pub LiveProfiles:usize,
	pub Orphan:bool,
}

/// Aggregate counts for the certificate and report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counts {
	pub Commands:usize,
	pub Menus:usize,
	pub Keybindings:usize,
	pub ExtensionPoints:usize,
	pub Configurations:usize,
	pub Views:usize,
	pub ViewContainers:usize,
	pub ContextKeys:usize,
	pub APIProposals:usize,
	pub ActivationEvents:usize,
	pub ExtensionDependencies:usize,
	pub Languages:usize,
	pub Grammars:usize,
	pub Themes:usize,
	pub Extensions:usize,
	pub WorkbenchModules:usize,
	pub Edges:usize,
	pub Orphans:usize,
	pub PruneCandidates:usize,
	pub Profiles:usize,
}

/// The complete contribution graph.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graph {
	pub Schema:String,
	pub Digest:String,
	pub Counts:Counts,
	pub Commands:Vec<CommandNode>,
	pub Menus:Vec<MenuNode>,
	pub Keybindings:Vec<KeybindingNode>,
	pub ExtensionPoints:Vec<ExtensionPointNode>,
	pub Configurations:Vec<ConfigurationNode>,
	pub Views:Vec<ViewNode>,
	pub ViewContainers:Vec<ViewContainerNode>,
	pub ContextKeys:Vec<ContextKeyNode>,
	pub APIProposals:Vec<APIProposalNode>,
	pub ActivationEvents:Vec<ActivationEventNode>,
	pub ExtensionDependencies:Vec<ExtensionDependencyNode>,
	pub Languages:Vec<LanguageNode>,
	pub Grammars:Vec<GrammarNode>,
	pub Themes:Vec<ThemeNode>,
	pub Extensions:Vec<ExtensionNode>,
	pub WorkbenchModules:Vec<ModuleNode>,
	pub Edges:Vec<Edge>,
	pub Orphans:Vec<Orphan>,
	pub PruneCandidates:Vec<PruneCandidate>,
	pub Liveness:Vec<ProfileLiveness>,
	pub Gates:Vec<GateDefinition>,
	pub Findings:Vec<GraphFinding>,
	pub Inputs:Vec<InputDigest>,
}
