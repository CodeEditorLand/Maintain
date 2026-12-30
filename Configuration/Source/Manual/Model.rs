//! # Manual::Model: the catalog the generated build manual renders

use bbtree::unsync::BBTreeMap;

/// Every build dimension the generated manual covers, plus the semantic
/// metadata digest of the Registry/Ownership/WorkspaceTopology/Dependency
/// sources that generated counts and links derive from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
	pub Profiles:Vec<Profile>,

	pub Flavors:Vec<Flavor>,

	pub Shells:Vec<Shell>,

	pub Presets:Vec<Preset>,

	pub Icons:Vec<IconEntry>,

	pub Templates:BBTreeMap<String, String>,

	/// Semantic digest of the Registry, Ownership, WorkspaceTopology and
	/// Dependency metadata sources that generated counts and links derive from.
	pub Metadata_Digest:String,
}

/// One icon variant and the recipe it was rendered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconEntry {
	pub Key:String,

	pub Label:String,

	pub Accent:String,

	pub Source:String,

	pub Variant:Icon::Variant::Enum,
}

/// The five preset dimensions that describe one route.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Dimensions {
	pub Shell:String,

	pub Workbench:String,

	pub ExtensionHost:String,

	pub Transport:String,

	pub Compile:String,
}

/// One named route preset and the profiles that select it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Preset {
	pub Name:String,

	pub Dimensions:Dimensions,

	pub Profiles:Vec<String>,
}

/// One route profile and the conditions it selects.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Profile {
	pub Name:String,

	pub Preset:String,

	pub Dimensions:Dimensions,

	pub LandRoute:String,

	pub Variant:String,

	pub Pack:String,

	pub Boot:bool,

	pub Rest:String,

	pub CargoProfile:String,

	pub Features:Vec<String>,

	pub IconKey:String,

	pub DefaultFlavor:Vec<String>,

	pub Environment:BBTreeMap<String, String>,
}

/// One flavor overlay, or the no-overlay Default flavor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Flavor {
	pub Name:String,

	pub Overlay:Option<String>,

	pub Summary:String,

	pub IconKey:String,

	pub OverlayValues:BBTreeMap<String, String>,

	pub Environment:BBTreeMap<String, String>,

	pub DefaultForShells:Vec<String>,

	pub Profiles:Vec<String>,
}

/// One shell variant and its default resolution.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Shell {
	pub Name:String,

	pub Slug:String,

	pub Summary:String,

	pub IconKey:String,

	pub DefaultFlavor:Vec<String>,

	pub ShellPage:String,

	pub WorkbenchEntry:String,

	pub Pack:String,

	pub Boot:bool,

	pub LandRoute:String,

	pub Environment:BBTreeMap<String, String>,

	pub Profiles:Vec<String>,
}
