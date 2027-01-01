//! # Manual::Model: the catalog the generated build manual renders

/// Validates one Catalog row: Metadata_Digest is required.
pub fn Validate_Catalog(Body: &Catalog) -> Result<(), String> {

	if Body.Metadata_Digest.trim().is_empty() {
		return Err(String::from("ManualCatalog: Metadata_Digest is required"));
	}

	Ok(())
}

// Canonical ManualCatalog Container kind (`Body = Catalog`).
Carrier::Define_Container_Kind!(
	CatalogKind,

	"ManualCatalog",

	Catalog,

	Columns = [
		"Profiles",

		"Flavors",

		"Shells",

		"Presets",

		"Icons",

		"Templates",

		"Metadata_Digest"
	],

	Validate = Validate_Catalog
);

/// Canonical Container row for one Catalog.
pub type CatalogContainer = Carrier::Row<CatalogKind>;

impl Catalog {

	/// Wraps this Catalog row as one canonical Container row.
	pub fn As_Container(&self) -> CatalogContainer {
		CatalogContainer::From_Body(
			format!("ManualCatalog:{}", self.Metadata_Digest),

			self.clone(),
		)
	}
}

/// Validates one IconEntry row: Key is required.
pub fn Validate_IconEntry(Body: &IconEntry) -> Result<(), String> {

	if Body.Key.trim().is_empty() {
		return Err(String::from("ManualIconEntry: Key is required"));
	}

	Ok(())
}

// Canonical ManualIconEntry Container kind (`Body = IconEntry`).
Carrier::Define_Container_Kind!(
	IconEntryKind,

	"ManualIconEntry",

	IconEntry,

	Columns = ["Key", "Label", "Accent", "Source", "Variant"],

	Validate = Validate_IconEntry
);

/// Canonical Container row for one IconEntry.
pub type IconEntryContainer = Carrier::Row<IconEntryKind>;

impl IconEntry {

	/// Wraps this IconEntry row as one canonical Container row.
	pub fn As_Container(&self) -> IconEntryContainer {
		IconEntryContainer::From_Body(
			format!("ManualIconEntry:{}", self.Key),

			self.clone(),
		)
	}
}

/// Validates one Dimensions row: Shell is required.
pub fn Validate_Dimensions(Body: &Dimensions) -> Result<(), String> {

	if Body.Shell.trim().is_empty() {
		return Err(String::from("ManualDimensions: Shell is required"));
	}

	Ok(())
}

// Canonical ManualDimensions Container kind (`Body = Dimensions`).
Carrier::Define_Container_Kind!(
	DimensionsKind,

	"ManualDimensions",

	Dimensions,

	Columns = ["Shell", "Workbench", "ExtensionHost", "Transport", "Compile"],

	Validate = Validate_Dimensions
);

/// Canonical Container row for one Dimensions.
pub type DimensionsContainer = Carrier::Row<DimensionsKind>;

impl Dimensions {

	/// Wraps this Dimensions row as one canonical Container row.
	pub fn As_Container(&self) -> DimensionsContainer {
		DimensionsContainer::From_Body(
			format!("ManualDimensions:{}", self.Shell),

			self.clone(),
		)
	}
}

/// Validates one Preset row: Name is required.
pub fn Validate_Preset(Body: &Preset) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("ManualPreset: Name is required"));
	}

	Ok(())
}

// Canonical ManualPreset Container kind (`Body = Preset`).
Carrier::Define_Container_Kind!(
	PresetKind,

	"ManualPreset",

	Preset,

	Columns = ["Name", "Dimensions", "Profiles"],

	Validate = Validate_Preset
);

/// Canonical Container row for one Preset.
pub type PresetContainer = Carrier::Row<PresetKind>;

impl Preset {

	/// Wraps this Preset row as one canonical Container row.
	pub fn As_Container(&self) -> PresetContainer {
		PresetContainer::From_Body(
			format!("ManualPreset:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Profile row: Name is required.
pub fn Validate_Profile(Body: &Profile) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("ManualProfile: Name is required"));
	}

	Ok(())
}

// Canonical ManualProfile Container kind (`Body = Profile`).
Carrier::Define_Container_Kind!(
	ProfileKind,

	"ManualProfile",

	Profile,

	Columns = [
		"Name",

		"Preset",

		"Dimensions",

		"LandRoute",

		"Variant",

		"Pack",

		"Boot",

		"Rest",

		"CargoProfile",

		"Features",

		"IconKey",

		"DefaultFlavor",

		"Environment"
	],

	Validate = Validate_Profile
);

/// Canonical Container row for one Profile.
pub type ProfileContainer = Carrier::Row<ProfileKind>;

impl Profile {

	/// Wraps this Profile row as one canonical Container row.
	pub fn As_Container(&self) -> ProfileContainer {
		ProfileContainer::From_Body(
			format!("ManualProfile:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Flavor row: Name is required.
pub fn Validate_Flavor(Body: &Flavor) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("ManualFlavor: Name is required"));
	}

	Ok(())
}

// Canonical ManualFlavor Container kind (`Body = Flavor`).
Carrier::Define_Container_Kind!(
	FlavorKind,

	"ManualFlavor",

	Flavor,

	Columns = [
		"Name",

		"Overlay",

		"Summary",

		"IconKey",

		"OverlayValues",

		"Environment",

		"DefaultForShells",

		"Profiles"
	],

	Validate = Validate_Flavor
);

/// Canonical Container row for one Flavor.
pub type FlavorContainer = Carrier::Row<FlavorKind>;

impl Flavor {

	/// Wraps this Flavor row as one canonical Container row.
	pub fn As_Container(&self) -> FlavorContainer {
		FlavorContainer::From_Body(
			format!("ManualFlavor:{}", self.Name),

			self.clone(),
		)
	}
}

/// Validates one Shell row: Name is required.
pub fn Validate_Shell(Body: &Shell) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("ManualShell: Name is required"));
	}

	Ok(())
}

// Canonical ManualShell Container kind (`Body = Shell`).
Carrier::Define_Container_Kind!(
	ShellKind,

	"ManualShell",

	Shell,

	Columns = [
		"Name",

		"Slug",

		"Summary",

		"IconKey",

		"DefaultFlavor",

		"ShellPage",

		"WorkbenchEntry",

		"Pack",

		"Boot",

		"LandRoute",

		"Environment",

		"Profiles"
	],

	Validate = Validate_Shell
);

/// Canonical Container row for one Shell.
pub type ShellContainer = Carrier::Row<ShellKind>;

impl Shell {

	/// Wraps this Shell row as one canonical Container row.
	pub fn As_Container(&self) -> ShellContainer {
		ShellContainer::From_Body(
			format!("ManualShell:{}", self.Name),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

/// Every build dimension the generated manual covers, plus the semantic
/// metadata digest of the Registry/Ownership/WorkspaceTopology/Dependency
/// sources that generated counts and links derive from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {

	pub Profiles: Vec<Profile>,

	pub Flavors: Vec<Flavor>,

	pub Shells: Vec<Shell>,

	pub Presets: Vec<Preset>,

	pub Icons: Vec<IconEntry>,

	pub Templates: BBTreeMap<String, String>,

	/// Semantic digest of the Registry, Ownership, WorkspaceTopology and
	/// Dependency metadata sources that generated counts and links derive
	/// from.
	pub Metadata_Digest: String,
}

/// One icon variant and the recipe it was rendered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconEntry {

	pub Key: String,

	pub Label: String,

	pub Accent: String,

	pub Source: String,

	pub Variant: Icon::Variant::IconVariant,
}

/// The five preset dimensions that describe one route.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Dimensions {

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Compile: String,
}

/// One named route preset and the profiles that select it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Preset {

	pub Name: String,

	pub Dimensions: Dimensions,

	pub Profiles: Vec<String>,
}

/// One route profile and the conditions it selects.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Profile {

	pub Name: String,

	pub Preset: String,

	pub Dimensions: Dimensions,

	pub LandRoute: String,

	pub Variant: String,

	pub Pack: String,

	pub Boot: bool,

	pub Rest: String,

	pub CargoProfile: String,

	pub Features: Vec<String>,

	pub IconKey: String,

	pub DefaultFlavor: Vec<String>,

	pub Environment: BBTreeMap<String, String>,
}

/// One flavor overlay, or the no-overlay Default flavor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Flavor {

	pub Name: String,

	pub Overlay: Option<String>,

	pub Summary: String,

	pub IconKey: String,

	pub OverlayValues: BBTreeMap<String, String>,

	pub Environment: BBTreeMap<String, String>,

	pub DefaultForShells: Vec<String>,

	pub Profiles: Vec<String>,
}

/// One shell variant and its default resolution.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Shell {

	pub Name: String,

	pub Slug: String,

	pub Summary: String,

	pub IconKey: String,

	pub DefaultFlavor: Vec<String>,

	pub ShellPage: String,

	pub WorkbenchEntry: String,

	pub Pack: String,

	pub Boot: bool,

	pub LandRoute: String,

	pub Environment: BBTreeMap<String, String>,

	pub Profiles: Vec<String>,
}
