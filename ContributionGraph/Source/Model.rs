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

	pub Profile: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Product: String,

	pub Variant: String,

	pub Features: Vec<String>,

	pub ReachableSides: Vec<String>,

	pub LiveEntries: Vec<String>,

	pub LiveCommands: usize,

	pub LiveMenus: usize,

	pub LiveKeybindings: usize,

	pub LiveConfigurations: usize,

	pub LiveViews: usize,

	pub LiveViewContainers: usize,

	pub LiveContextKeys: usize,

	pub LiveAPIProposals: usize,

	pub LiveActivationEvents: usize,

	pub LiveExtensionDependencies: usize,

	pub LiveLanguages: usize,

	pub LiveGrammars: usize,

	pub LiveThemes: usize,

	pub LiveExtensions: usize,

	pub LiveModules: usize,

	pub LiveExtensionPoints: usize,
}

/// One structured finding included in the report and projections.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphFinding {

	pub Severity: String,

	pub Code: String,

	pub Message: String,

	pub Subject: Option<String>,
}

/// One gate expression documented in the report and projections.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GateDefinition {

	pub Kind: String,

	pub Expression: String,
}

/// One direct input's SHA-256.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputDigest {

	pub Path: String,

	pub SHA256: String,
}

/// One contribution node that no static edge consumes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Orphan {

	pub Kind: String,

	pub ID: String,

	pub Reason: String,
}

/// One conservative prune candidate with its confidence.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PruneCandidate {

	pub Kind: String,

	pub ID: String,

	pub Reason: String,

	pub Confidence: String,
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
	pub From: String,
	pub To: String,
	pub Kind: String,
}

/// One registered command.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CommandNode {
	pub ID: String,
	pub Side: String,
	pub Owners: Vec<String>,
	pub Modules: Vec<String>,
	pub MenuRefs: usize,
	pub KeybindingRefs: usize,
	pub ActivationRefs: usize,
	pub ExtensionRefs: usize,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One menu entry.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuNode {
	pub ID: String,
	pub Command: String,
	pub Menu: String,
	pub When: String,
	pub Group: String,
	pub Module: String,
	pub Line: u64,
	pub Source: String,
	pub CommandKnown: bool,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One keybinding rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeybindingNode {
	pub ID: String,
	pub Command: String,
	pub Key: String,
	pub When: String,
	pub Platform: String,
	pub Module: String,
	pub Line: u64,
	pub Source: String,
	pub CommandKnown: bool,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One extension point registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionPointNode {
	pub ID: String,
	pub Owner: String,
	pub Module: String,
	pub Line: u64,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One configuration key (manifest or source declared).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigurationNode {
	pub Key: String,
	pub Type: String,
	pub Source: String,
	pub Module: String,
	pub Line: u64,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One view.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewNode {
	pub ID: String,
	pub Container: String,
	pub Name: String,
	pub When: String,
	pub Source: String,
	pub Module: String,
	pub Line: u64,
	pub ContainerKnown: bool,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One view container.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewContainerNode {
	pub ID: String,
	pub Location: String,
	pub Title: String,
	pub Source: String,
	pub Module: String,
	pub Line: u64,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One context key declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextKeyNode {
	pub ID: String,
	pub Module: String,
	pub Line: u64,
	pub Referenced: bool,
	pub References: usize,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One API proposal and the built-in extensions that enable it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct APIProposalNode {
	pub ID: String,
	pub Proposal: String,
	pub EnabledBy: Vec<String>,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One activation event edge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ActivationEventNode {
	pub ID: String,
	pub Event: String,
	pub Extension: String,
	pub Declared: bool,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One extension dependency or pack edge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionDependencyNode {
	pub ID: String,
	pub From: String,
	pub To: String,
	pub Kind: String,
	pub Resolved: bool,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One language contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguageNode {
	pub ID: String,
	pub Owners: Vec<String>,
	pub FileExtensions: Vec<String>,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One grammar contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GrammarNode {
	pub ID: String,
	pub Language: String,
	pub ScopeName: String,
	pub Path: String,
	pub Owner: String,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One theme/icon-theme contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeNode {
	pub ID: String,
	pub Kind: String,
	pub Label: String,
	pub UITheme: String,
	pub Path: String,
	pub Owner: String,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// One built-in extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtensionNode {
	pub ID: String,
	pub Directory: String,
	pub Version: String,
	pub Main: String,
	pub Browser: String,
	pub LiveProfiles: usize,
}

/// One workbench module in the reachable import graph.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleNode {
	pub Module: String,
	pub ReachableIn: Vec<String>,
	pub ImportedBy: Vec<String>,
	pub FactRefs: usize,
	pub LiveProfiles: usize,
	pub Orphan: bool,
}

/// Aggregate counts for the certificate and report.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counts {
	pub Commands: usize,
	pub Menus: usize,
	pub Keybindings: usize,
	pub ExtensionPoints: usize,
	pub Configurations: usize,
	pub Views: usize,
	pub ViewContainers: usize,
	pub ContextKeys: usize,
	pub APIProposals: usize,
	pub ActivationEvents: usize,
	pub ExtensionDependencies: usize,
	pub Languages: usize,
	pub Grammars: usize,
	pub Themes: usize,
	pub Extensions: usize,
	pub WorkbenchModules: usize,
	pub Edges: usize,
	pub Orphans: usize,
	pub PruneCandidates: usize,
	pub Profiles: usize,
}

/// The complete contribution graph.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Graph {
	pub Schema: String,
	pub Digest: String,
	pub Counts: Counts,
	pub Commands: Vec<CommandNode>,
	pub Menus: Vec<MenuNode>,
	pub Keybindings: Vec<KeybindingNode>,
	pub ExtensionPoints: Vec<ExtensionPointNode>,
	pub Configurations: Vec<ConfigurationNode>,
	pub Views: Vec<ViewNode>,
	pub ViewContainers: Vec<ViewContainerNode>,
	pub ContextKeys: Vec<ContextKeyNode>,
	pub APIProposals: Vec<APIProposalNode>,
	pub ActivationEvents: Vec<ActivationEventNode>,
	pub ExtensionDependencies: Vec<ExtensionDependencyNode>,
	pub Languages: Vec<LanguageNode>,
	pub Grammars: Vec<GrammarNode>,
	pub Themes: Vec<ThemeNode>,
	pub Extensions: Vec<ExtensionNode>,
	pub WorkbenchModules: Vec<ModuleNode>,
	pub Edges: Vec<Edge>,
	pub Orphans: Vec<Orphan>,
	pub PruneCandidates: Vec<PruneCandidate>,
	pub Liveness: Vec<ProfileLiveness>,
	pub Gates: Vec<GateDefinition>,
	pub Findings: Vec<GraphFinding>,
	pub Inputs: Vec<InputDigest>,
}

/// Validates one ProfileLiveness row: Profile are required.
pub fn Validate_ProfileLiveness(Body: &ProfileLiveness) -> Result<(), String> {
	if Body.Profile.trim().is_empty() {
		return Err(format!(
			"contribution-graph ProfileLiveness: Profile are required"
		));
	}

	Ok(())
}

// Canonical ProfileLiveness Container kind (`Body = ProfileLiveness`).
Common::Define_Notice_Kind!(
	ProfileLivenessKind,
	"ContributionGraphProfileLiveness",
	ProfileLiveness,
	Columns = [
		"Profile",
		"Shell",
		"Workbench",
		"ExtensionHost",
		"Product",
		"Variant",
		"Features",
		"ReachableSides",
		"LiveEntries",
		"LiveCommands",
		"LiveMenus",
		"LiveKeybindings",
		"LiveConfigurations",
		"LiveViews",
		"LiveViewContainers",
		"LiveContextKeys",
		"LiveAPIProposals",
		"LiveActivationEvents",
		"LiveExtensionDependencies",
		"LiveLanguages",
		"LiveGrammars",
		"LiveThemes",
		"LiveExtensions",
		"LiveModules",
		"LiveExtensionPoints"
	],

	Validate = Validate_ProfileLiveness
);

/// Canonical Container row for one ProfileLiveness.
pub type ProfileLivenessContainer = Common::Notice::Row<ProfileLivenessKind>;

impl ProfileLiveness {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ProfileLivenessContainer {
		ProfileLivenessContainer::From_Body(
			format!("ProfileLiveness:{}", self.Profile),

			self.clone(),
		)
	}
}

/// Validates one GraphFinding row: Severity, Code, Message are required.
pub fn Validate_GraphFinding(Body: &GraphFinding) -> Result<(), String> {

	if Body.Severity.trim().is_empty()

		|| Body.Code.trim().is_empty()

		|| Body.Message.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph GraphFinding: Severity, Code, Message are required"
		));
	}

	Ok(())
}

// Canonical GraphFinding Container kind (`Body = GraphFinding`).
Common::Define_Notice_Kind!(
	GraphFindingKind,

	"ContributionGraphGraphFinding",

	GraphFinding,

	Columns = ["Severity", "Code", "Message", "Subject"],

	Validate = Validate_GraphFinding
);

/// Canonical Container row for one GraphFinding.
pub type GraphFindingContainer = Common::Notice::Row<GraphFindingKind>;

impl GraphFinding {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> GraphFindingContainer {
		GraphFindingContainer::From_Body(
			format!("GraphFinding:{}", self.Severity),

			self.clone(),
		)
	}
}

/// Validates one GateDefinition row: Kind, Expression are required.
pub fn Validate_GateDefinition(Body: &GateDefinition) -> Result<(), String> {

	if Body.Kind.trim().is_empty() || Body.Expression.trim().is_empty() {
		return Err(format!(
			"contribution-graph GateDefinition: Kind, Expression are required"
		));
	}

	Ok(())
}

// Canonical GateDefinition Container kind (`Body = GateDefinition`).
Common::Define_Notice_Kind!(
	GateDefinitionKind,

	"ContributionGraphGateDefinition",

	GateDefinition,

	Columns = ["Kind", "Expression"],

	Validate = Validate_GateDefinition
);

/// Canonical Container row for one GateDefinition.
pub type GateDefinitionContainer = Common::Notice::Row<GateDefinitionKind>;

impl GateDefinition {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> GateDefinitionContainer {
		GateDefinitionContainer::From_Body(
			format!("GateDefinition:{}", self.Kind),

			self.clone(),
		)
	}
}

/// Validates one InputDigest row: Path, SHA256 are required.
pub fn Validate_InputDigest(Body: &InputDigest) -> Result<(), String> {

	if Body.Path.trim().is_empty() || Body.SHA256.trim().is_empty() {
		return Err(format!(
			"contribution-graph InputDigest: Path, SHA256 are required"
		));
	}

	Ok(())
}

// Canonical InputDigest Container kind (`Body = InputDigest`).
Common::Define_Notice_Kind!(
	InputDigestKind,

	"ContributionGraphInputDigest",

	InputDigest,

	Columns = ["Path", "SHA256"],

	Validate = Validate_InputDigest
);

/// Canonical Container row for one InputDigest.
pub type InputDigestContainer = Common::Notice::Row<InputDigestKind>;

impl InputDigest {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> InputDigestContainer {
		InputDigestContainer::From_Body(
			format!("InputDigest:{}", self.Path),

			self.clone(),
		)
	}
}

/// Validates one Orphan row: Kind, ID, Reason are required.
pub fn Validate_Orphan(Body: &Orphan) -> Result<(), String> {

	if Body.Kind.trim().is_empty()

		|| Body.ID.trim().is_empty()

		|| Body.Reason.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph Orphan: Kind, ID, Reason are required"
		));
	}

	Ok(())
}

// Canonical Orphan Container kind (`Body = Orphan`).
Common::Define_Notice_Kind!(
	OrphanKind,

	"ContributionGraphOrphan",

	Orphan,

	Columns = ["Kind", "ID", "Reason"],

	Validate = Validate_Orphan
);

/// Canonical Container row for one Orphan.
pub type OrphanContainer = Common::Notice::Row<OrphanKind>;

impl Orphan {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> OrphanContainer {
		OrphanContainer::From_Body(
			format!("Orphan:{}", self.Kind),

			self.clone(),
		)
	}
}

/// Validates one PruneCandidate row: Kind, ID, Reason, Confidence are required.
pub fn Validate_PruneCandidate(Body: &PruneCandidate) -> Result<(), String> {

	if Body.Kind.trim().is_empty()

		|| Body.ID.trim().is_empty()

		|| Body.Reason.trim().is_empty()

		|| Body.Confidence.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph PruneCandidate: Kind, ID, Reason, Confidence are required"
		));
	}

	Ok(())
}

// Canonical PruneCandidate Container kind (`Body = PruneCandidate`).
Common::Define_Notice_Kind!(
	PruneCandidateKind,

	"ContributionGraphPruneCandidate",

	PruneCandidate,

	Columns = ["Kind", "ID", "Reason", "Confidence"],

	Validate = Validate_PruneCandidate
);

/// Canonical Container row for one PruneCandidate.
pub type PruneCandidateContainer = Common::Notice::Row<PruneCandidateKind>;

impl PruneCandidate {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> PruneCandidateContainer {
		PruneCandidateContainer::From_Body(
			format!("PruneCandidate:{}", self.Kind),

			self.clone(),
		)
	}
}

/// Validates one Edge row: From, To, Kind are required.
pub fn Validate_Edge(Body: &Edge) -> Result<(), String> {

	if Body.From.trim().is_empty()

		|| Body.To.trim().is_empty()

		|| Body.Kind.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph Edge: From, To, Kind are required"
		));
	}

	Ok(())
}

// Canonical Edge Container kind (`Body = Edge`).
Common::Define_Notice_Kind!(
	EdgeKind,

	"ContributionGraphEdge",

	Edge,

	Columns = ["From", "To", "Kind"],

	Validate = Validate_Edge
);

/// Canonical Container row for one Edge.
pub type EdgeContainer = Common::Notice::Row<EdgeKind>;

impl Edge {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> EdgeContainer {
		EdgeContainer::From_Body(format!("Edge:{}", self.From), self.clone())
	}
}

/// Validates one CommandNode row: ID, Side are required.
pub fn Validate_CommandNode(Body: &CommandNode) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Side.trim().is_empty() {
		return Err(format!(
			"contribution-graph CommandNode: ID, Side are required"
		));
	}

	Ok(())
}

// Canonical CommandNode Container kind (`Body = CommandNode`).
Common::Define_Notice_Kind!(
	CommandNodeKind,

	"ContributionGraphCommandNode",

	CommandNode,

	Columns = [
		"ID",

		"Side",

		"Owners",

		"Modules",

		"MenuRefs",

		"KeybindingRefs",

		"ActivationRefs",

		"ExtensionRefs",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_CommandNode
);

/// Canonical Container row for one CommandNode.
pub type CommandNodeContainer = Common::Notice::Row<CommandNodeKind>;

impl CommandNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> CommandNodeContainer {
		CommandNodeContainer::From_Body(
			format!("CommandNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one MenuNode row: ID, Command, Menu, Module are required.
pub fn Validate_MenuNode(Body: &MenuNode) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Command.trim().is_empty()

		|| Body.Menu.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph MenuNode: ID, Command, Menu, Module are required"
		));
	}

	Ok(())
}

// Canonical MenuNode Container kind (`Body = MenuNode`).
Common::Define_Notice_Kind!(
	MenuNodeKind,

	"ContributionGraphMenuNode",

	MenuNode,

	Columns = [
		"ID",

		"Command",

		"Menu",

		"When",

		"Group",

		"Module",

		"Line",

		"Source",

		"CommandKnown",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_MenuNode
);

/// Canonical Container row for one MenuNode.
pub type MenuNodeContainer = Common::Notice::Row<MenuNodeKind>;

impl MenuNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> MenuNodeContainer {
		MenuNodeContainer::From_Body(
			format!("MenuNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one KeybindingNode row: ID, Command, Key, Module are required.
pub fn Validate_KeybindingNode(Body: &KeybindingNode) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Command.trim().is_empty()

		|| Body.Key.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph KeybindingNode: ID, Command, Key, Module are required"
		));
	}

	Ok(())
}

// Canonical KeybindingNode Container kind (`Body = KeybindingNode`).
Common::Define_Notice_Kind!(
	KeybindingNodeKind,

	"ContributionGraphKeybindingNode",

	KeybindingNode,

	Columns = [
		"ID",

		"Command",

		"Key",

		"When",

		"Platform",

		"Module",

		"Line",

		"Source",

		"CommandKnown",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_KeybindingNode
);

/// Canonical Container row for one KeybindingNode.
pub type KeybindingNodeContainer = Common::Notice::Row<KeybindingNodeKind>;

impl KeybindingNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> KeybindingNodeContainer {
		KeybindingNodeContainer::From_Body(
			format!("KeybindingNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ExtensionPointNode row: ID, Owner, Module are required.
pub fn Validate_ExtensionPointNode(
	Body: &ExtensionPointNode,
) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Owner.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ExtensionPointNode: ID, Owner, Module are required"
		));
	}

	Ok(())
}

// Canonical ExtensionPointNode Container kind (`Body = ExtensionPointNode`).
Common::Define_Notice_Kind!(
	ExtensionPointNodeKind,

	"ContributionGraphExtensionPointNode",

	ExtensionPointNode,

	Columns = ["ID", "Owner", "Module", "Line", "LiveProfiles", "Orphan"],

	Validate = Validate_ExtensionPointNode
);

/// Canonical Container row for one ExtensionPointNode.
pub type ExtensionPointNodeContainer =
	Common::Notice::Row<ExtensionPointNodeKind>;

impl ExtensionPointNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ExtensionPointNodeContainer {
		ExtensionPointNodeContainer::From_Body(
			format!("ExtensionPointNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ConfigurationNode row: Key, Type, Source are required.
pub fn Validate_ConfigurationNode(
	Body: &ConfigurationNode,
) -> Result<(), String> {

	if Body.Key.trim().is_empty()

		|| Body.Type.trim().is_empty()

		|| Body.Source.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ConfigurationNode: Key, Type, Source are required"
		));
	}

	Ok(())
}

// Canonical ConfigurationNode Container kind (`Body = ConfigurationNode`).
Common::Define_Notice_Kind!(
	ConfigurationNodeKind,

	"ContributionGraphConfigurationNode",

	ConfigurationNode,

	Columns =
		["Key", "Type", "Source", "Module", "Line", "LiveProfiles", "Orphan"],

	Validate = Validate_ConfigurationNode
);

/// Canonical Container row for one ConfigurationNode.
pub type ConfigurationNodeContainer =
	Common::Notice::Row<ConfigurationNodeKind>;

impl ConfigurationNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ConfigurationNodeContainer {
		ConfigurationNodeContainer::From_Body(
			format!("ConfigurationNode:{}", self.Key),

			self.clone(),
		)
	}
}

/// Validates one ViewNode row: ID, Container, Name, Module are required.
pub fn Validate_ViewNode(Body: &ViewNode) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Container.trim().is_empty()

		|| Body.Name.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ViewNode: ID, Container, Name, Module are required"
		));
	}

	Ok(())
}

// Canonical ViewNode Container kind (`Body = ViewNode`).
Common::Define_Notice_Kind!(
	ViewNodeKind,

	"ContributionGraphViewNode",

	ViewNode,

	Columns = [
		"ID",

		"Container",

		"Name",

		"When",

		"Source",

		"Module",

		"Line",

		"ContainerKnown",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_ViewNode
);

/// Canonical Container row for one ViewNode.
pub type ViewNodeContainer = Common::Notice::Row<ViewNodeKind>;

impl ViewNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ViewNodeContainer {
		ViewNodeContainer::From_Body(
			format!("ViewNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ViewContainerNode row: ID, Location, Title, Module are
/// required.
pub fn Validate_ViewContainerNode(
	Body: &ViewContainerNode,
) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Location.trim().is_empty()

		|| Body.Title.trim().is_empty()

		|| Body.Module.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ViewContainerNode: ID, Location, Title, Module are required"
		));
	}

	Ok(())
}

// Canonical ViewContainerNode Container kind (`Body = ViewContainerNode`).
Common::Define_Notice_Kind!(
	ViewContainerNodeKind,

	"ContributionGraphViewContainerNode",

	ViewContainerNode,

	Columns = [
		"ID",

		"Location",

		"Title",

		"Source",

		"Module",

		"Line",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_ViewContainerNode
);

/// Canonical Container row for one ViewContainerNode.
pub type ViewContainerNodeContainer =
	Common::Notice::Row<ViewContainerNodeKind>;

impl ViewContainerNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ViewContainerNodeContainer {
		ViewContainerNodeContainer::From_Body(
			format!("ViewContainerNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ContextKeyNode row: ID, Module are required.
pub fn Validate_ContextKeyNode(Body: &ContextKeyNode) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Module.trim().is_empty() {
		return Err(format!(
			"contribution-graph ContextKeyNode: ID, Module are required"
		));
	}

	Ok(())
}

// Canonical ContextKeyNode Container kind (`Body = ContextKeyNode`).
Common::Define_Notice_Kind!(
	ContextKeyNodeKind,

	"ContributionGraphContextKeyNode",

	ContextKeyNode,

	Columns = [
		"ID",

		"Module",

		"Line",

		"Referenced",

		"References",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_ContextKeyNode
);

/// Canonical Container row for one ContextKeyNode.
pub type ContextKeyNodeContainer = Common::Notice::Row<ContextKeyNodeKind>;

impl ContextKeyNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ContextKeyNodeContainer {
		ContextKeyNodeContainer::From_Body(
			format!("ContextKeyNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one APIProposalNode row: ID, Proposal are required.
pub fn Validate_APIProposalNode(Body: &APIProposalNode) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Proposal.trim().is_empty() {
		return Err(format!(
			"contribution-graph APIProposalNode: ID, Proposal are required"
		));
	}

	Ok(())
}

// Canonical APIProposalNode Container kind (`Body = APIProposalNode`).
Common::Define_Notice_Kind!(
	APIProposalNodeKind,

	"ContributionGraphAPIProposalNode",

	APIProposalNode,

	Columns = ["ID", "Proposal", "EnabledBy", "LiveProfiles", "Orphan"],

	Validate = Validate_APIProposalNode
);

/// Canonical Container row for one APIProposalNode.
pub type APIProposalNodeContainer = Common::Notice::Row<APIProposalNodeKind>;

impl APIProposalNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> APIProposalNodeContainer {
		APIProposalNodeContainer::From_Body(
			format!("APIProposalNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ActivationEventNode row: ID, Event, Extension are required.
pub fn Validate_ActivationEventNode(
	Body: &ActivationEventNode,
) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Event.trim().is_empty()

		|| Body.Extension.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ActivationEventNode: ID, Event, Extension are required"
		));
	}

	Ok(())
}

// Canonical ActivationEventNode Container kind (`Body = ActivationEventNode`).
Common::Define_Notice_Kind!(
	ActivationEventNodeKind,

	"ContributionGraphActivationEventNode",

	ActivationEventNode,

	Columns =
		["ID", "Event", "Extension", "Declared", "LiveProfiles", "Orphan"],

	Validate = Validate_ActivationEventNode
);

/// Canonical Container row for one ActivationEventNode.
pub type ActivationEventNodeContainer =
	Common::Notice::Row<ActivationEventNodeKind>;

impl ActivationEventNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ActivationEventNodeContainer {
		ActivationEventNodeContainer::From_Body(
			format!("ActivationEventNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ExtensionDependencyNode row: ID, From, To, Kind are required.
pub fn Validate_ExtensionDependencyNode(
	Body: &ExtensionDependencyNode,
) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.From.trim().is_empty()

		|| Body.To.trim().is_empty()

		|| Body.Kind.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ExtensionDependencyNode: ID, From, To, Kind are required"
		));
	}

	Ok(())
}

// Canonical ExtensionDependencyNode Container kind (`Body =
// ExtensionDependencyNode`).
Common::Define_Notice_Kind!(
	ExtensionDependencyNodeKind,

	"ContributionGraphExtensionDependencyNode",

	ExtensionDependencyNode,

	Columns =
		["ID", "From", "To", "Kind", "Resolved", "LiveProfiles", "Orphan"],

	Validate = Validate_ExtensionDependencyNode
);

/// Canonical Container row for one ExtensionDependencyNode.
pub type ExtensionDependencyNodeContainer =
	Common::Notice::Row<ExtensionDependencyNodeKind>;

impl ExtensionDependencyNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ExtensionDependencyNodeContainer {
		ExtensionDependencyNodeContainer::From_Body(
			format!("ExtensionDependencyNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one LanguageNode row: ID are required.
pub fn Validate_LanguageNode(Body: &LanguageNode) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(format!(
			"contribution-graph LanguageNode: ID are required"
		));
	}

	Ok(())
}

// Canonical LanguageNode Container kind (`Body = LanguageNode`).
Common::Define_Notice_Kind!(
	LanguageNodeKind,

	"ContributionGraphLanguageNode",

	LanguageNode,

	Columns = ["ID", "Owners", "FileExtensions", "LiveProfiles", "Orphan"],

	Validate = Validate_LanguageNode
);

/// Canonical Container row for one LanguageNode.
pub type LanguageNodeContainer = Common::Notice::Row<LanguageNodeKind>;

impl LanguageNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> LanguageNodeContainer {
		LanguageNodeContainer::From_Body(
			format!("LanguageNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one GrammarNode row: ID, Language, ScopeName, Path are required.
pub fn Validate_GrammarNode(Body: &GrammarNode) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Language.trim().is_empty()

		|| Body.ScopeName.trim().is_empty()

		|| Body.Path.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph GrammarNode: ID, Language, ScopeName, Path are required"
		));
	}

	Ok(())
}

// Canonical GrammarNode Container kind (`Body = GrammarNode`).
Common::Define_Notice_Kind!(
	GrammarNodeKind,

	"ContributionGraphGrammarNode",

	GrammarNode,

	Columns = [
		"ID",

		"Language",

		"ScopeName",

		"Path",

		"Owner",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_GrammarNode
);

/// Canonical Container row for one GrammarNode.
pub type GrammarNodeContainer = Common::Notice::Row<GrammarNodeKind>;

impl GrammarNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> GrammarNodeContainer {
		GrammarNodeContainer::From_Body(
			format!("GrammarNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ThemeNode row: ID, Kind, Label, Path are required.
pub fn Validate_ThemeNode(Body: &ThemeNode) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Kind.trim().is_empty()

		|| Body.Label.trim().is_empty()

		|| Body.Path.trim().is_empty()

	{
		return Err(format!(
			"contribution-graph ThemeNode: ID, Kind, Label, Path are required"
		));
	}

	Ok(())
}

// Canonical ThemeNode Container kind (`Body = ThemeNode`).
Common::Define_Notice_Kind!(
	ThemeNodeKind,

	"ContributionGraphThemeNode",

	ThemeNode,

	Columns = [
		"ID",

		"Kind",

		"Label",

		"UITheme",

		"Path",

		"Owner",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_ThemeNode
);

/// Canonical Container row for one ThemeNode.
pub type ThemeNodeContainer = Common::Notice::Row<ThemeNodeKind>;

impl ThemeNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ThemeNodeContainer {
		ThemeNodeContainer::From_Body(
			format!("ThemeNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ExtensionNode row: ID, Directory are required.
pub fn Validate_ExtensionNode(Body: &ExtensionNode) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Directory.trim().is_empty() {
		return Err(format!(
			"contribution-graph ExtensionNode: ID, Directory are required"
		));
	}

	Ok(())
}

// Canonical ExtensionNode Container kind (`Body = ExtensionNode`).
Common::Define_Notice_Kind!(
	ExtensionNodeKind,

	"ContributionGraphExtensionNode",

	ExtensionNode,

	Columns = ["ID", "Directory", "Version", "Main", "Browser", "LiveProfiles"],

	Validate = Validate_ExtensionNode
);

/// Canonical Container row for one ExtensionNode.
pub type ExtensionNodeContainer = Common::Notice::Row<ExtensionNodeKind>;

impl ExtensionNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ExtensionNodeContainer {
		ExtensionNodeContainer::From_Body(
			format!("ExtensionNode:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ModuleNode row: Module are required.
pub fn Validate_ModuleNode(Body: &ModuleNode) -> Result<(), String> {

	if Body.Module.trim().is_empty() {
		return Err(format!(
			"contribution-graph ModuleNode: Module are required"
		));
	}

	Ok(())
}

// Canonical ModuleNode Container kind (`Body = ModuleNode`).
Common::Define_Notice_Kind!(
	ModuleNodeKind,

	"ContributionGraphModuleNode",

	ModuleNode,

	Columns = [
		"Module",

		"ReachableIn",

		"ImportedBy",

		"FactRefs",

		"LiveProfiles",

		"Orphan"
	],

	Validate = Validate_ModuleNode
);

/// Canonical Container row for one ModuleNode.
pub type ModuleNodeContainer = Common::Notice::Row<ModuleNodeKind>;

impl ModuleNode {

	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ModuleNodeContainer {
		ModuleNodeContainer::From_Body(
			format!("ModuleNode:{}", self.Module),

			self.clone(),
		)
	}
}

// Canonical contribution-graph counts Container kind (`Body = Counts`).
Common::Define_Notice_Kind!(
	CountsKind,

	"ContributionGraphCounts",

	Counts,

	Columns = [
		"Commands",

		"Menus",

		"Keybindings",

		"ExtensionPoints",

		"Configurations",

		"Views",

		"ViewContainers",

		"ContextKeys",

		"APIProposals",

		"ActivationEvents",

		"ExtensionDependencies",

		"Languages",

		"Grammars",

		"Themes",

		"Extensions",

		"WorkbenchModules",

		"Edges",

		"Orphans",

		"PruneCandidates",

		"Profiles"
	]
);

/// Canonical Container row for the aggregate counts.
pub type CountsContainer = Common::Notice::Row<CountsKind>;

impl Counts {

	/// Total graph rows across every node table, measured in Containers (1 row
	/// = 1 C).
	pub fn Total(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(
			(self.Commands
				+ self.Menus
				+ self.Keybindings
				+ self.ExtensionPoints
				+ self.Configurations
				+ self.Views
				+ self.ViewContainers
				+ self.ContextKeys
				+ self.APIProposals
				+ self.ActivationEvents
				+ self.ExtensionDependencies
				+ self.Languages
				+ self.Grammars
				+ self.Themes
				+ self.Extensions
				+ self.WorkbenchModules
				+ self.Edges
				+ self.Orphans
				+ self.PruneCandidates) as u64,
		)
	}

	/// Wraps these counts as one canonical Container row.
	pub fn As_Container(&self) -> CountsContainer {
		CountsContainer::From_Body(
			String::from("ContributionGraph:Counts"),

			self.clone(),
		)
	}
}

/// Validates the contribution graph: schema, digest, counts and node key
/// identities.
pub fn Validate_Graph(Body: &Graph) -> Result<(), String> {

	if Body.Schema.trim().is_empty() || Body.Digest.trim().is_empty() {
		return Err(String::from(
			"contribution-graph: Schema and Digest are required",
		));
	}

	let Counts = &Body.Counts;

	let Expected: [(&str, usize, usize); 19] = [
		("Commands", Counts.Commands, Body.Commands.len()),

		("Menus", Counts.Menus, Body.Menus.len()),

		("Keybindings", Counts.Keybindings, Body.Keybindings.len()),

		("ExtensionPoints", Counts.ExtensionPoints, Body.ExtensionPoints.len()),

		("Configurations", Counts.Configurations, Body.Configurations.len()),

		("Views", Counts.Views, Body.Views.len()),

		("ViewContainers", Counts.ViewContainers, Body.ViewContainers.len()),

		("ContextKeys", Counts.ContextKeys, Body.ContextKeys.len()),

		("APIProposals", Counts.APIProposals, Body.APIProposals.len()),

		(
			"ActivationEvents",

			Counts.ActivationEvents,

			Body.ActivationEvents.len(),
		),

		(
			"ExtensionDependencies",

			Counts.ExtensionDependencies,

			Body.ExtensionDependencies.len(),
		),

		("Languages", Counts.Languages, Body.Languages.len()),

		("Grammars", Counts.Grammars, Body.Grammars.len()),

		("Themes", Counts.Themes, Body.Themes.len()),

		("Extensions", Counts.Extensions, Body.Extensions.len()),

		(
			"WorkbenchModules",

			Counts.WorkbenchModules,

			Body.WorkbenchModules.len(),
		),

		("Edges", Counts.Edges, Body.Edges.len()),

		("Orphans", Counts.Orphans, Body.Orphans.len()),

		("PruneCandidates", Counts.PruneCandidates, Body.PruneCandidates.len()),
	];

	for (Label, Counted, Actual) in Expected {
		if Counted != Actual {
			return Err(format!(
				"contribution-graph counts: {Label} counted {Counted} != rows {Actual}"
			));
		}
	}

	Ok(())
}

// Canonical contribution-graph Container kind (`Body = Graph`).
Common::Define_Notice_Kind!(
	GraphKind,

	"ContributionGraphGraph",

	Graph,

	Columns = [
		"Schema",

		"Digest",

		"Counts",

		"Commands",

		"Menus",

		"Keybindings",

		"ExtensionPoints",

		"Configurations",

		"Views",

		"ViewContainers",

		"ContextKeys",

		"APIProposals",

		"ActivationEvents",

		"ExtensionDependencies",

		"Languages",

		"Grammars",

		"Themes",

		"Extensions",

		"WorkbenchModules",

		"Edges",

		"Orphans",

		"PruneCandidates",

		"Liveness",

		"Gates",

		"Findings",

		"Inputs"
	],

	Validate = Validate_Graph
);

/// Canonical Container row for the complete contribution graph.
pub type GraphContainer = Common::Notice::Row<GraphKind>;

impl Graph {

	/// Wraps this graph as one canonical Container row.
	pub fn As_Container(&self) -> GraphContainer {
		GraphContainer::From_Body(
			String::from("ContributionGraph:Graph"),

			self.clone(),
		)
	}
}
