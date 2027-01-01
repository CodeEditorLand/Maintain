//! # Tools::TauriSurface: Mountain's Tauri security surface, derived in Rust
//!
//! ## Contract
//!
//! - Sources of truth: the `generate_handler![...]` block in Mountain's
//!   `Binary/Main/Entry/Window/Build.rs` (resolved to `#[tauri::command]`
//!   definitions by Rust function name; the wire name is `rename = "..."` when
//!   present, the Rust fn name otherwise), the capability policy in
//!   `Element/Mountain/Configuration/TauriSecurity.json`, authored webview
//!   sources (`@tauri-apps/api/*` imports, literal `plugin:<name>|<command>`
//!   invocations, `data-tauri-drag-region`), the CSP in `tauri.conf.json` and
//!   the static MIME table in `Hosted::MIME::FromExtension::ROWS`.
//! - Derives `Element/Mountain/permissions/default.toml`,
//!   `Element/Mountain/capabilities/<name>.json` and
//!   `Element/Mountain/Configuration/Generated/Tauri/Security.rs`.
//! - Also derives the additive per-profile projection from the one
//!   feature/capability graph (`FeatureCore::Resolve::All`, whose typed
//!   `FeatureSnapshot.CargoFeatures` already expands default members,
//!   `FeatureCore` route gates, tier-derived features and the Air sidecar
//!   projection through the registry `Requires` closure):
//!   `Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs`
//!   (typed profile-indexed table with deduplicated surfaces; profile rows
//!   derive both identifiers from the profile name through one macro table) and
//!   `Element/Mountain/permissions/profiles/<profile>.toml` (profile-exact app
//!   permission aggregates). The profile-exact capability document stays in
//!   memory on `ProfileProjection.CapabilityJSON` for the opt-in build override
//!   (`TauriConfigOverride` derives it fresh through `ProfileProjectionFor`);
//!   no per-profile JSON or `Manifest.json` file is emitted. The aggregate
//!   `default` artifacts keep their historical bytes; the profile projection
//!   uses `CommandsForFeatures` so gated handlers are granted only by profiles
//!   that enable their `#[cfg(feature = "...")]` gate.
//! - `Verb::Enum::Generate { Check }`: write-if-changed (through
//!   `Runtime::Project::Fn`); `--Check` fails when any artefact would change.
//! - `Verb::Enum::Verify`: read-only validation of freshness, ACL completeness,
//!   capability permission validity/minimality, loopback remote patterns, CSP
//!   shape and cross-profile agreement, and the MIME table.
//! - `Check(Root) -> ValidateModel::Report::Report`: the same validation in the
//!   shared `Maintain Validate` report shape (registered as `tauri-surface`).
//! - `MUST` parse Rust with `syn` (with a regex fallback when a file does not
//!   parse), JSON with `serde_json` and TOML with `toml` (mechanism: parser
//!   calls below).
//!
//! ## Limits
//!
//! - Does not execute JavaScript or build Tauri; it is a static model.
//! - Gated (`#[cfg(feature = ...)]`) handlers are listed unconditionally: an
//!   allow entry for a command absent from the current build is inert. The
//!   profile projection is the least-privilege view: it lists a gated handler
//!   only for profiles whose resolved feature set enables its gate.
//! - Does not own the shared validation harness; `Check` is called by `Maintain
//!   Validate` and its registry lives in `Validate::Registry`.
//!
//! Because: the capability ACL must be derived from the same handler
//! registrations the binary compiles, not hand-maintained in parallel.

// Canonical ConfigurationCapabilityPolicy Container kind (`Body =
// CapabilityPolicy`).
Common::Define_Notice_Kind!(
	CapabilityPolicyKind,
	"ConfigurationCapabilityPolicy",
	CapabilityPolicy,
	Columns = ["Schema", "Windows", "Remote", "App_Permissions"]
);

/// Canonical Container row for one CapabilityPolicy.
pub type CapabilityPolicyContainer = Common::Notice::Row<CapabilityPolicyKind>;

impl CapabilityPolicy {
	/// Wraps this CapabilityPolicy row as one canonical Container row.
	pub fn As_Container(&self) -> CapabilityPolicyContainer {
		CapabilityPolicyContainer::From_Body(
			String::from("ConfigurationCapabilityPolicy"),
			self.clone(),
		)
	}
}

// Canonical ConfigurationRemotePolicy Container kind (`Body = RemotePolicy`).
Common::Define_Notice_Kind!(
	RemotePolicyKind,
	"ConfigurationRemotePolicy",
	RemotePolicy,
	Columns = ["URLs"]
);

/// Canonical Container row for one RemotePolicy.
pub type RemotePolicyContainer = Common::Notice::Row<RemotePolicyKind>;

impl RemotePolicy {
	/// Wraps this RemotePolicy row as one canonical Container row.
	pub fn As_Container(&self) -> RemotePolicyContainer {
		RemotePolicyContainer::From_Body(
			String::from("ConfigurationRemotePolicy"),
			self.clone(),
		)
	}
}

// Canonical ConfigurationDescriptor Container kind (`Body = Descriptor`).
Common::Define_Notice_Kind!(
	DescriptorKind,
	"ConfigurationDescriptor",
	Descriptor,
	Columns =
		["Capabilities", "Command_Sources", "Webview_Sources", "MIME_Table"]
);

/// Canonical Container row for one Descriptor.
pub type DescriptorContainer = Common::Notice::Row<DescriptorKind>;

impl Descriptor {
	/// Wraps this Descriptor row as one canonical Container row.
	pub fn As_Container(&self) -> DescriptorContainer {
		DescriptorContainer::From_Body(
			String::from("ConfigurationDescriptor"),
			self.clone(),
		)
	}
}

/// Validates one Capability row: Identifier is required.
pub fn Validate_Capability(Body: &Capability) -> Result<(), String> {
	if Body.Identifier.trim().is_empty() {
		return Err(String::from(
			"ConfigurationCapability: Identifier is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationCapability Container kind (`Body = Capability`).
Common::Define_Notice_Kind!(
	CapabilityKind,
	"ConfigurationCapability",
	Capability,
	Columns = ["Schema", "Identifier", "Windows", "Remote", "Permissions"],
	Validate = Validate_Capability
);

/// Canonical Container row for one Capability.
pub type CapabilityContainer = Common::Notice::Row<CapabilityKind>;

impl Capability {
	/// Wraps this Capability row as one canonical Container row.
	pub fn As_Container(&self) -> CapabilityContainer {
		CapabilityContainer::From_Body(
			format!("ConfigurationCapability:{}", self.Identifier),
			self.clone(),
		)
	}
}

/// Validates one HandlerEntry row: Path is required.
pub fn Validate_HandlerEntry(Body: &HandlerEntry) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationHandlerEntry: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationHandlerEntry Container kind (`Body = HandlerEntry`).
Common::Define_Notice_Kind!(
	HandlerEntryKind,
	"ConfigurationHandlerEntry",
	HandlerEntry,
	Columns = ["Fn_Name", "Path", "Cfg"],
	Validate = Validate_HandlerEntry
);

/// Canonical Container row for one HandlerEntry.
pub type HandlerEntryContainer = Common::Notice::Row<HandlerEntryKind>;

impl HandlerEntry {
	/// Wraps this HandlerEntry row as one canonical Container row.
	pub fn As_Container(&self) -> HandlerEntryContainer {
		HandlerEntryContainer::From_Body(
			format!("ConfigurationHandlerEntry:{}", self.Path),
			self.clone(),
		)
	}
}

/// Validates one RegisteredCommand row: Path is required.
pub fn Validate_RegisteredCommand(
	Body: &RegisteredCommand,
) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRegisteredCommand: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRegisteredCommand Container kind (`Body =
// RegisteredCommand`).
Common::Define_Notice_Kind!(
	RegisteredCommandKind,
	"ConfigurationRegisteredCommand",
	RegisteredCommand,
	Columns = ["Fn_Name", "Wire", "Cfg", "Path"],
	Validate = Validate_RegisteredCommand
);

/// Canonical Container row for one RegisteredCommand.
pub type RegisteredCommandContainer =
	Common::Notice::Row<RegisteredCommandKind>;

impl RegisteredCommand {
	/// Wraps this RegisteredCommand row as one canonical Container row.
	pub fn As_Container(&self) -> RegisteredCommandContainer {
		RegisteredCommandContainer::From_Body(
			format!("ConfigurationRegisteredCommand:{}", self.Path),
			self.clone(),
		)
	}
}

/// Validates one CommandDefinition row: File is required.
pub fn Validate_CommandDefinition(
	Body: &CommandDefinition,
) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from(
			"ConfigurationCommandDefinition: File is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationCommandDefinition Container kind (`Body =
// CommandDefinition`).
Common::Define_Notice_Kind!(
	CommandDefinitionKind,
	"ConfigurationCommandDefinition",
	CommandDefinition,
	Columns = ["Wire", "File"],
	Validate = Validate_CommandDefinition
);

/// Canonical Container row for one CommandDefinition.
pub type CommandDefinitionContainer =
	Common::Notice::Row<CommandDefinitionKind>;

impl CommandDefinition {
	/// Wraps this CommandDefinition row as one canonical Container row.
	pub fn As_Container(&self) -> CommandDefinitionContainer {
		CommandDefinitionContainer::From_Body(
			format!("ConfigurationCommandDefinition:{}", self.File),
			self.clone(),
		)
	}
}

// Canonical ConfigurationParsedPermissions Container kind (`Body =
// ParsedPermissions`).
Common::Define_Notice_Kind!(
	ParsedPermissionsKind,
	"ConfigurationParsedPermissions",
	ParsedPermissions,
	Columns = ["Allow", "Identifiers", "AggregatePermissions"]
);

/// Canonical Container row for one ParsedPermissions.
pub type ParsedPermissionsContainer =
	Common::Notice::Row<ParsedPermissionsKind>;

impl ParsedPermissions {
	/// Wraps this ParsedPermissions row as one canonical Container row.
	pub fn As_Container(&self) -> ParsedPermissionsContainer {
		ParsedPermissionsContainer::From_Body(
			String::from("ConfigurationParsedPermissions"),
			self.clone(),
		)
	}
}

/// Validates one PermissionReference row: Namespace is required.
pub fn Validate_PermissionReference(
	Body: &PermissionReference,
) -> Result<(), String> {
	if Body.Namespace.trim().is_empty() {
		return Err(String::from(
			"ConfigurationPermissionReference: Namespace is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationPermissionReference Container kind (`Body =
// PermissionReference`).
Common::Define_Notice_Kind!(
	PermissionReferenceKind,
	"ConfigurationPermissionReference",
	PermissionReference,
	Columns = ["Namespace", "Identifiers", "DefaultIncludes"],
	Validate = Validate_PermissionReference
);

/// Canonical Container row for one PermissionReference.
pub type PermissionReferenceContainer =
	Common::Notice::Row<PermissionReferenceKind>;

impl PermissionReference {
	/// Wraps this PermissionReference row as one canonical Container row.
	pub fn As_Container(&self) -> PermissionReferenceContainer {
		PermissionReferenceContainer::From_Body(
			format!("ConfigurationPermissionReference:{}", self.Namespace),
			self.clone(),
		)
	}
}

// Canonical ConfigurationPermissionCatalog Container kind (`Body =
// PermissionCatalog`).
Common::Define_Notice_Kind!(
	PermissionCatalogKind,
	"ConfigurationPermissionCatalog",
	PermissionCatalog,
	Columns = ["Namespaces", "App"]
);

/// Canonical Container row for one PermissionCatalog.
pub type PermissionCatalogContainer =
	Common::Notice::Row<PermissionCatalogKind>;

impl PermissionCatalog {
	/// Wraps this PermissionCatalog row as one canonical Container row.
	pub fn As_Container(&self) -> PermissionCatalogContainer {
		PermissionCatalogContainer::From_Body(
			String::from("ConfigurationPermissionCatalog"),
			self.clone(),
		)
	}
}

/// Validates one ClassifiedPermission row: Local is required.
pub fn Validate_ClassifiedPermission(
	Body: &ClassifiedPermission,
) -> Result<(), String> {
	if Body.Local.trim().is_empty() {
		return Err(String::from(
			"ConfigurationClassifiedPermission: Local is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationClassifiedPermission Container kind (`Body =
// ClassifiedPermission`).
Common::Define_Notice_Kind!(
	ClassifiedPermissionKind,
	"ConfigurationClassifiedPermission",
	ClassifiedPermission,
	Columns = ["Namespace", "Local", "Core"],
	Validate = Validate_ClassifiedPermission
);

/// Canonical Container row for one ClassifiedPermission.
pub type ClassifiedPermissionContainer =
	Common::Notice::Row<ClassifiedPermissionKind>;

impl ClassifiedPermission {
	/// Wraps this ClassifiedPermission row as one canonical Container row.
	pub fn As_Container(&self) -> ClassifiedPermissionContainer {
		ClassifiedPermissionContainer::From_Body(
			format!("ConfigurationClassifiedPermission:{}", self.Local),
			self.clone(),
		)
	}
}

/// Validates one RedundantGrant row: Permission is required.
pub fn Validate_RedundantGrant(Body: &RedundantGrant) -> Result<(), String> {
	if Body.Permission.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRedundantGrant: Permission is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRedundantGrant Container kind (`Body =
// RedundantGrant`).
Common::Define_Notice_Kind!(
	RedundantGrantKind,
	"ConfigurationRedundantGrant",
	RedundantGrant,
	Columns = ["Permission", "Aggregate"],
	Validate = Validate_RedundantGrant
);

/// Canonical Container row for one RedundantGrant.
pub type RedundantGrantContainer = Common::Notice::Row<RedundantGrantKind>;

impl RedundantGrant {
	/// Wraps this RedundantGrant row as one canonical Container row.
	pub fn As_Container(&self) -> RedundantGrantContainer {
		RedundantGrantContainer::From_Body(
			format!("ConfigurationRedundantGrant:{}", self.Permission),
			self.clone(),
		)
	}
}

// Canonical ConfigurationPermissionValidation Container kind (`Body =
// PermissionValidation`).
Common::Define_Notice_Kind!(
	PermissionValidationKind,
	"ConfigurationPermissionValidation",
	PermissionValidation,
	Columns = ["Errors", "Redundant"]
);

/// Canonical Container row for one PermissionValidation.
pub type PermissionValidationContainer =
	Common::Notice::Row<PermissionValidationKind>;

impl PermissionValidation {
	/// Wraps this PermissionValidation row as one canonical Container row.
	pub fn As_Container(&self) -> PermissionValidationContainer {
		PermissionValidationContainer::From_Body(
			String::from("ConfigurationPermissionValidation"),
			self.clone(),
		)
	}
}

/// Validates one MIMERow row: Extension is required.
pub fn Validate_MIMERow(Body: &MIMERow) -> Result<(), String> {
	if Body.Extension.trim().is_empty() {
		return Err(String::from(
			"ConfigurationMIMERow: Extension is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationMIMERow Container kind (`Body = MIMERow`).
Common::Define_Notice_Kind!(
	MIMERowKind,
	"ConfigurationMIMERow",
	MIMERow,
	Columns = ["Extension", "MediaType"],
	Validate = Validate_MIMERow
);

/// Canonical Container row for one MIMERow.
pub type MIMERowContainer = Common::Notice::Row<MIMERowKind>;

impl MIMERow {
	/// Wraps this MIMERow row as one canonical Container row.
	pub fn As_Container(&self) -> MIMERowContainer {
		MIMERowContainer::From_Body(
			format!("ConfigurationMIMERow:{}", self.Extension),
			self.clone(),
		)
	}
}

// Canonical ConfigurationArtifacts Container kind (`Body = Artifacts`).
Common::Define_Notice_Kind!(
	ArtifactsKind,
	"ConfigurationArtifacts",
	Artifacts,
	Columns = ["Files", "Commands", "Required", "Descriptor", "Profiles"]
);

/// Canonical Container row for one Artifacts.
pub type ArtifactsContainer = Common::Notice::Row<ArtifactsKind>;

impl Artifacts {
	/// Wraps this Artifacts row as one canonical Container row.
	pub fn As_Container(&self) -> ArtifactsContainer {
		ArtifactsContainer::From_Body(
			String::from("ConfigurationArtifacts"),
			self.clone(),
		)
	}
}

/// Validates one ProfileProjection row: Profile is required.
pub fn Validate_ProfileProjection(
	Body: &ProfileProjection,
) -> Result<(), String> {
	if Body.Profile.trim().is_empty() {
		return Err(String::from(
			"ConfigurationProfileProjection: Profile is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationProfileProjection Container kind (`Body =
// ProfileProjection`).
Common::Define_Notice_Kind!(
	ProfileProjectionKind,
	"ConfigurationProfileProjection",
	ProfileProjection,
	Columns = [
		"Profile",
		"CargoProfile",
		"Features",
		"CapabilityIdentifier",
		"PermissionIdentifier",
		"Permissions",
		"AllowedCommands",
		"Csp",
		"CapabilityJSON",
		"PermissionTOML"
	],
	Validate = Validate_ProfileProjection
);

/// Canonical Container row for one ProfileProjection.
pub type ProfileProjectionContainer =
	Common::Notice::Row<ProfileProjectionKind>;

impl ProfileProjection {
	/// Wraps this ProfileProjection row as one canonical Container row.
	pub fn As_Container(&self) -> ProfileProjectionContainer {
		ProfileProjectionContainer::From_Body(
			format!("ConfigurationProfileProjection:{}", self.Profile),
			self.clone(),
		)
	}
}

// Canonical ConfigurationProfileSurface Container kind (`Body =
// ProfileSurface`).
Common::Define_Notice_Kind!(
	ProfileSurfaceKind,
	"ConfigurationProfileSurface",
	ProfileSurface,
	Columns = ["Permissions", "AllowedCommands", "Csp"]
);

/// Canonical Container row for one ProfileSurface.
pub type ProfileSurfaceContainer = Common::Notice::Row<ProfileSurfaceKind>;

impl ProfileSurface {
	/// Wraps this ProfileSurface row as one canonical Container row.
	pub fn As_Container(&self) -> ProfileSurfaceContainer {
		ProfileSurfaceContainer::From_Body(
			String::from("ConfigurationProfileSurface"),
			self.clone(),
		)
	}
}

/// Validates one ProfileManifestRow row: Name is required.
pub fn Validate_ProfileManifestRow(
	Body: &ProfileManifestRow,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"ConfigurationProfileManifestRow: Name is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationProfileManifestRow Container kind (`Body =
// ProfileManifestRow`).
Common::Define_Notice_Kind!(
	ProfileManifestRowKind,
	"ConfigurationProfileManifestRow",
	ProfileManifestRow,
	Columns = [
		"Name",
		"CapabilityIdentifier",
		"PermissionIdentifier",
		"Surface",
		"AllowedCommands",
		"Permissions",
		"CspDirectives"
	],
	Validate = Validate_ProfileManifestRow
);

/// Canonical Container row for one ProfileManifestRow.
pub type ProfileManifestRowContainer =
	Common::Notice::Row<ProfileManifestRowKind>;

impl ProfileManifestRow {
	/// Wraps this ProfileManifestRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProfileManifestRowContainer {
		ProfileManifestRowContainer::From_Body(
			format!("ConfigurationProfileManifestRow:{}", self.Name),
			self.clone(),
		)
	}
}

// Canonical ConfigurationValidation Container kind (`Body = Validation`).
Common::Define_Notice_Kind!(
	ValidationKind,
	"ConfigurationValidation",
	Validation,
	Columns = [
		"Errors",
		"Warnings",
		"RegisteredCommands",
		"RegisteredWireNames",
		"RequiredWebviewPermissions",
		"MIMERows",
		"ProfileCount",
		"ProfileSurfaces",
		"TransportManifest",
		"TauriConfigFactRows"
	]
);

/// Canonical Container row for one Validation.
pub type ValidationContainer = Common::Notice::Row<ValidationKind>;

impl Validation {
	/// Wraps this Validation row as one canonical Container row.
	pub fn As_Container(&self) -> ValidationContainer {
		ValidationContainer::From_Body(
			format!("ConfigurationValidation:{}", self.RegisteredCommands),
			self.clone(),
		)
	}
}

/// Validates one ManifestArtifact row: Path is required.
pub fn Validate_ManifestArtifact(
	Body: &ManifestArtifact,
) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationManifestArtifact: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationManifestArtifact Container kind (`Body =
// ManifestArtifact`).
Common::Define_Notice_Kind!(
	ManifestArtifactKind,
	"ConfigurationManifestArtifact",
	ManifestArtifact,
	Columns = ["Path", "SHA256", "Bytes"],
	Validate = Validate_ManifestArtifact
);

/// Canonical Container row for one ManifestArtifact.
pub type ManifestArtifactContainer = Common::Notice::Row<ManifestArtifactKind>;

impl ManifestArtifact {
	/// Wraps this ManifestArtifact row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestArtifactContainer {
		ManifestArtifactContainer::From_Body(
			format!("ConfigurationManifestArtifact:{}", self.Path),
			self.clone(),
		)
	}
}

/// Validates one SurfaceManifest row: Schema is required.
pub fn Validate_SurfaceManifest(Body: &SurfaceManifest) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"ConfigurationSurfaceManifest: Schema is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationSurfaceManifest Container kind (`Body =
// SurfaceManifest`).
Common::Define_Notice_Kind!(
	SurfaceManifestKind,
	"ConfigurationSurfaceManifest",
	SurfaceManifest,
	Columns = [
		"Schema",
		"Descriptor",
		"RegisteredCommands",
		"UniqueWireNames",
		"GatedCommands",
		"RequiredPermissions",
		"Capabilities",
		"CspDirectives",
		"ProfileCount",
		"ProfileSurfaces",
		"Profiles",
		"MIMERows",
		"Artifacts"
	],
	Validate = Validate_SurfaceManifest
);

/// Canonical Container row for one SurfaceManifest.
pub type SurfaceManifestContainer = Common::Notice::Row<SurfaceManifestKind>;

impl SurfaceManifest {
	/// Wraps this SurfaceManifest row as one canonical Container row.
	pub fn As_Container(&self) -> SurfaceManifestContainer {
		SurfaceManifestContainer::From_Body(
			format!("ConfigurationSurfaceManifest:{}", self.Schema),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// The `Maintain Tools TauriSurface` operations.
pub mod Verb {
	/// Generate the artefacts, or validate the committed surface.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum TauriSurfaceVerbEnum {
		/// Write changed artefacts; `--Check` fails when any would change.
		#[command(name = "Generate")]
		Generate {
			/// Report stale artefacts and exit 1 instead of writing.
			#[arg(long = "Check", alias = "check")]
			Check: bool,
		},

		/// Read-only validation of the generated Tauri security surface.
		#[command(name = "Verify")]
		Verify,

		/// Print the shared `Hosted::Derivation::Certificate` provenance for
		/// this domain, optionally writing it to a file.
		#[command(name = "Certificate")]
		Certificate {
			/// Write the certificate JSON to this path instead of stdout.
			#[arg(long = "Out", alias = "out")]
			Out: Option<std::path::PathBuf>,
		},
	}
}

/// The Tauri security descriptor path.
pub const DESCRIPTOR: &str =
	"Element/Mountain/Configuration/TauriSecurity.json";

/// The generated app-level command permission file.
pub const PERMISSIONS: &str = "Element/Mountain/permissions/default.toml";

/// The generated capability directory.
pub const CAPABILITIES_DIR: &str = "Element/Mountain/capabilities";

/// Mountain's authored Rust source root.
pub const MOUNTAIN_SOURCE: &str = "Element/Mountain/Configuration/Source";

/// The vendored Tauri core permission references.
pub const CORE_PERMISSIONS: &str =
	"Dependency/Tauri/Dependency/Tauri/crates/tauri/permissions";

/// The vendored Tauri plugin roots.
pub const PLUGIN_PERMISSIONS: &str =
	"Dependency/Tauri/Dependency/PluginsWorkspace/plugins";

/// The tracked base Tauri config.
pub const TAURI_CONFIG_BASE: &str = ::ToolsCore::TauriConfig::BASE;

/// The release profile config, when present.
pub const TAURI_CONFIG_PROD: &str = ::ToolsCore::TauriConfig::PROD;

/// The Microsoft Store profile config, when present.
pub const TAURI_CONFIG_STORE: &str = ::ToolsCore::TauriConfig::STORE;

/// The generated typed Rust table.
pub const GENERATED_SECURITY: &str =
	"Element/Mountain/Configuration/Generated/Tauri/Security.rs";

/// The generated typed profile-indexed security table (deduplicated surfaces
/// keyed by every resolved Land profile).
pub const GENERATED_SECURITY_PROFILES: &str =
	"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs";

/// Per-profile app permission files, discovered by Tauri's recursive
/// `permissions/**/*` scan. They only define identifiers; nothing is granted
/// until a capability references the profile-scoped identifier.
pub const PROFILE_PERMISSIONS_DIR: &str =
	"Element/Mountain/permissions/profiles";

/// Capability identifier prefix of one profile-exact capability.
pub const PROFILE_CAPABILITY_PREFIX: &str = "land-profile-";

/// App permission identifier prefix of one profile-exact command aggregate.
pub const PROFILE_PERMISSION_PREFIX: &str = "allow-mountain-commands-";

/// Opt-in build-driver environment flag (`=1`) that makes the Tauri config
/// override inline the active profile's capability. Off by default.
pub const PROFILE_ACL_ENV: &str = "LAND_TAURI_PROFILE_ACL";

/// Profile/feature inputs read by the per-profile projection. They are the
/// same canonical inputs `FeatureMatrix::Derive` fingerprints for its profile
/// rows (the knowledge counts do not affect the Tauri surface).
const PROFILE_INPUT_ROOTS: &[&str] = &[
	".config/land/profiles.toml",
	Common::Profile::Layout::Build::GeneratedPairingsFile::Const,
	Common::Profile::Layout::Build::GeneratedProfileDescriptorsFile::Const,
	Common::Profile::Layout::Build::GeneratedProfilesDirectory::Const,
	"Element/Mountain/Cargo.toml",
	"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",
	"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",
];

/// The canonical `Land.Certificate/1` provenance certificate for this
/// generator (one `Hosted::Derivation::Certificate`: Deriver key, input and
/// output digest rows, typed surface facts in `Metadata`).
pub const CERTIFICATE: &str =
	"Element/Mountain/Configuration/Generated/Tauri/Certificate.json";

/// The default static MIME table source.
pub const DEFAULT_MIME_TABLE: &str =
	"Substrate/Hosted/Source/MIME/FromExtension.rs";

/// The knowledge store holding the typed `Store::Upstream::TauriConfig` rows.
pub const TAURI_CONFIG_FACT: &str = "Target/Knowledge.redb";

/// Canonical section input recorded in the certificate: the Tauri
/// configuration fact rows, not the whole store file.
pub const TAURI_CONFIG_FACT_SECTION: &str =
	"Target/Knowledge.redb#Upstream.TauriConfig";

/// The one command that regenerates every artefact.
pub const REGENERATE_COMMAND: &str =
	"cargo run -q -p Maintain -- Tools TauriSurface Generate";

/// Core plugin names that carry the `core:` permission prefix.
const CORE_PLUGINS: &[&str] = &[
	"app",
	"event",
	"image",
	"menu",
	"path",
	"resources",
	"tray",
	"webview",
	"window",
];

/// Authored source extensions scanned for webview plugin usage.
const SOURCE_EXTENSIONS: &[&str] =
	&["ts", "tsx", "cts", "js", "mjs", "cjs", "astro", "html", "vue", "svelte"];

/// Directories skipped while scanning authored webview sources.
const SKIP_DIRECTORIES: &[&str] = &[
	"Generated",
	"Test",
	"Tests",
	"Target",
	"node_modules",
	"Documentation",
	".git",
	"__snapshots__",
];

/// CSP directives recognised by the validator.
const CSP_DIRECTIVES: &[&str] = &[
	"base-uri",
	"block-all-mixed-content",
	"child-src",
	"connect-src",
	"default-src",
	"font-src",
	"form-action",
	"frame-ancestors",
	"frame-src",
	"img-src",
	"manifest-src",
	"media-src",
	"navigate-to",
	"object-src",
	"plugin-types",
	"prefetch-src",
	"report-to",
	"report-uri",
	"require-trusted-types-for",
	"sandbox",
	"script-src",
	"script-src-attr",
	"script-src-elem",
	"style-src",
	"style-src-attr",
	"style-src-elem",
	"trusted-types",
	"upgrade-insecure-requests",
	"worker-src",
];

/// Loopback hosts accepted in capability remote URL patterns.
const LOOPBACK_HOSTS: &[&str] = &["localhost", "127.0.0.1", "[::1]"];

/// One capability policy row from `TauriSecurity.json`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CapabilityPolicy {
	/// The `$schema` value copied into the generated capability.
	#[serde(default, rename = "schema")]
	pub Schema: Option<String>,

	/// Window label patterns.
	#[serde(default, rename = "windows")]
	pub Windows: Vec<String>,

	/// Remote URL policy.
	#[serde(default, rename = "remote")]
	pub Remote: Option<RemotePolicy>,

	/// App-level permission identifiers granted in addition to derived ones.
	#[serde(default, rename = "appPermissions")]
	pub App_Permissions: Vec<String>,
}

/// The remote URL pattern list of one capability policy.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct RemotePolicy {
	/// Loopback URL patterns.
	#[serde(default, rename = "urls")]
	pub URLs: Vec<String>,
}

/// The parsed `TauriSecurity.json` descriptor.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Descriptor {
	/// Capability name -> policy.
	#[serde(default, rename = "capabilities")]
	pub Capabilities: BBTreeMap<String, CapabilityPolicy>,

	/// Files whose `generate_handler![...]` blocks register app commands.
	#[serde(default, rename = "commandSources")]
	pub Command_Sources: Vec<String>,

	/// Authored webview source roots scanned for plugin usage.
	#[serde(default, rename = "webviewSources")]
	pub Webview_Sources: Vec<String>,

	/// The static MIME table source path override.
	#[serde(default, rename = "mimeTable")]
	pub MIME_Table: Option<String>,
}

/// One generated capability document.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Capability {
	/// The schema reference, omitted when the descriptor omits it.
	#[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
	pub Schema: Option<String>,

	/// The capability identifier.
	#[serde(rename = "identifier")]
	pub Identifier: String,

	/// Window label patterns.
	#[serde(rename = "windows")]
	pub Windows: Vec<String>,

	/// Remote URL policy, omitted when the descriptor omits it.
	#[serde(rename = "remote", skip_serializing_if = "Option::is_none")]
	pub Remote: Option<RemotePolicy>,

	/// Sorted unique permission identifiers.
	#[serde(rename = "permissions")]
	pub Permissions: Vec<String>,
}

/// One entry of a `generate_handler![...]` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerEntry {
	/// The Rust function name (last path segment).
	pub Fn_Name: String,

	/// The full Rust path with whitespace removed.
	pub Path: String,

	/// Feature names of preceding `#[cfg(feature = "...")]` attributes.
	pub Cfg: Vec<String>,
}

/// One registered handler resolved to its Tauri wire name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredCommand {
	/// The Rust function name.
	pub Fn_Name: String,

	/// The Tauri wire name (`rename = "..."` wins).
	pub Wire: String,

	/// Feature gates on the registration entry.
	pub Cfg: Vec<String>,

	/// The full Rust path.
	pub Path: String,
}

/// One `#[tauri::command]` definition found in Mountain's sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDefinition {
	/// The Tauri wire name.
	pub Wire: String,

	/// The repo-relative posix path of the defining file.
	pub File: String,
}

/// The parsed aggregate permission file.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct ParsedPermissions {
	/// Every `commands.allow` wire name.
	pub Allow: Vec<String>,

	/// Every declared permission identifier.
	pub Identifiers: Vec<String>,

	/// The `[default]` aggregate's `permissions` entries.
	pub AggregatePermissions: Vec<String>,
}

/// One vendored permission reference document.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct PermissionReference {
	/// The permission namespace.
	pub Namespace: String,

	/// Every valid identifier in the namespace, including
	/// `<namespace>:default`.
	pub Identifiers: BBTreeSet<String>,

	/// Identifiers included by the namespace's `default` permission set.
	pub DefaultIncludes: Vec<String>,
}

/// The vendored core/plugin references plus Mountain's app permissions.
#[derive(Debug, Clone, Default)]
pub struct PermissionCatalog {
	/// Namespace -> reference.
	pub Namespaces: BBTreeMap<String, PermissionReference>,

	/// App-level permission identifiers (bare names).
	pub App: BBTreeSet<String>,
}

/// The result of classifying one permission identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedPermission {
	/// `core:<plugin>`, `<plugin>` or `None` for an app permission.
	pub Namespace: Option<String>,

	/// The local name after the namespace.
	pub Local: String,

	/// Whether the namespace is a core plugin (`core:<plugin>`).
	pub Core: bool,
}

/// One grant implied by a listed `default` aggregate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedundantGrant {
	/// The redundant permission.
	pub Permission: String,

	/// The aggregate that already implies it.
	pub Aggregate: String,
}

/// The outcome of validating one capability permission list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionValidation {
	/// Hard errors.
	pub Errors: Vec<String>,

	/// Grants already implied by a listed aggregate.
	pub Redundant: Vec<RedundantGrant>,
}

/// One static extension -> media-type row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MIMERow {
	/// Extension without the dot.
	pub Extension: String,

	/// Canonical media type.
	pub MediaType: String,
}

/// Every artefact the generator renders from the repository's current sources.
#[derive(Debug, Clone)]
pub struct Artifacts {
	/// Repo-relative path -> expected text, in generation order.
	pub Files: Vec<(String, String)>,

	/// Registered commands in registration order.
	pub Commands: Vec<RegisteredCommand>,

	/// Required webview permissions -> reasons.
	pub Required: BBTreeMap<String, BBTreeSet<String>>,

	/// The parsed descriptor.
	pub Descriptor: Descriptor,

	/// Profile-exact security projections, one per resolved Land profile in
	/// profile-name order. Purely derived from the canonical profile features,
	/// the resolved handler registrations, the descriptor and the CSP.
	pub Profiles: Vec<ProfileProjection>,
}

/// One resolved Land profile's exact Tauri security projection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProfileProjection {
	/// Land profile name (for example `production` or `debug-reactor`).
	pub Profile: String,

	/// Cargo profile the route builds with (`dev` or `release`).
	pub CargoProfile: String,

	/// Resolved Mountain Cargo features (route features plus tier-derived
	/// features), sorted and deduplicated.
	pub Features: Vec<String>,

	/// Capability identifier of the profile-exact capability document.
	pub CapabilityIdentifier: String,

	/// App permission identifier of the profile-exact command aggregate.
	pub PermissionIdentifier: String,

	/// Sorted unique webview/plugin permissions plus the profile-scoped app
	/// permission aggregate.
	pub Permissions: Vec<String>,

	/// Sorted unique application command wire names this profile may invoke.
	pub AllowedCommands: Vec<String>,

	/// CSP directive/value pairs for the profile's Tauri config.
	pub Csp: Vec<(String, String)>,

	/// Rendered capability document for the opt-in build override; it stays
	/// in memory and is never written to a file.
	pub CapabilityJSON: String,

	/// Rendered app permission TOML (`permissions/profiles/<profile>.toml`).
	pub PermissionTOML: String,
}

/// One deduplicated profile security surface: the parts of a projection that
/// are shared by every profile with identical grants.
///
/// `Permissions` holds only the shared permission identifiers (required
/// webview/plugin permissions and non-`default` `appPermissions`). The
/// profile-scoped command permission (`allow-mountain-commands-<profile>`) is
/// intentionally excluded from the equality key: every profile has a distinct
/// identifier, so including it would prevent any surfaces from collapsing.
/// The effective capability permissions of a profile are `Permissions` plus
/// the profile row's `PermissionIdentifier`.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct ProfileSurface {
	/// Sorted unique shared permission identifiers; the profile-scoped command
	/// permission is carried by `ProfileSecurity::PermissionIdentifier`.
	pub Permissions: Vec<String>,

	/// Sorted unique allowed application command wire names.
	pub AllowedCommands: Vec<String>,

	/// CSP directive/value pairs.
	pub Csp: Vec<(String, String)>,
}

/// One profile row recorded in the surface manifest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProfileManifestRow {
	/// Land profile name.
	pub Name: String,

	/// Profile-exact capability identifier.
	pub CapabilityIdentifier: String,

	/// Profile-exact app permission identifier.
	pub PermissionIdentifier: String,

	/// Index into the deduplicated surface table.
	pub Surface: usize,

	/// Number of allowed commands in the profile surface.
	pub AllowedCommands: usize,

	/// Number of granted permissions in the profile surface.
	pub Permissions: usize,

	/// Number of CSP directives in the profile surface.
	pub CspDirectives: usize,
}

/// The read-only validation result for the whole repository.
#[derive(Debug, Clone, Default)]
pub struct Validation {
	/// Hard errors.
	pub Errors: Vec<String>,

	/// Review notes.
	pub Warnings: Vec<String>,

	/// Registered handler count.
	pub RegisteredCommands: usize,

	/// Distinct wire names among registered handlers.
	pub RegisteredWireNames: usize,

	/// Sorted required webview permission identifiers.
	pub RequiredWebviewPermissions: Vec<String>,

	/// Static MIME row count.
	pub MIMERows: usize,

	/// Number of resolved profiles in the per-profile projection.
	pub ProfileCount: usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces: usize,

	/// Whether the generated transport manifest is present.
	pub TransportManifest: bool,

	/// The number of reflected tauriConfig fact rows, when cross-checked.
	pub TauriConfigFactRows: Option<usize>,
}

/// Validate the whole repository and return the shared-harness report.
///
/// Registered as `tauri-surface` by `Validate::Registry`.
pub fn Check(Root: &std::path::Path) -> ::ValidateModel::Report::Report {
	use ::ValidateModel::Report::Report;

	let Validated = ValidateRepository(Root);

	let mut Report = Report::New("tauri-surface");

	Report.Info(
		&format!(
			"registered commands: {} ({} unique wire names)",
			Validated.RegisteredCommands, Validated.RegisteredWireNames
		),
		"",
	);

	Report.Info(
		&format!(
			"required webview permissions: {}",
			match Validated.RequiredWebviewPermissions.is_empty() {
				true => String::from("(none)"),

				false => Validated.RequiredWebviewPermissions.join(", "),
			}
		),
		"",
	);

	Report.Info(&format!("static MIME rows: {}", Validated.MIMERows), "");

	Report.Info(
		&format!(
			"profile security projections: {} profiles, {} distinct surfaces",
			Validated.ProfileCount, Validated.ProfileSurfaces
		),
		"",
	);

	for Warning in &Validated.Warnings {
		Report.Warn(Warning, "");
	}

	for Error in &Validated.Errors {
		Report.Error(Error, "");
	}

	if Validated.Errors.is_empty() {
		Report.Pass("Tauri surface is fresh and valid", "");
	}

	Report
}

/// Run one `TauriSurface` operation; returns the process exit code.
///
/// # Errors
///
/// Returns a rendered message when the descriptor or an input cannot be read
/// or parsed.
pub fn Run(
	Root: &std::path::Path,
	Operation: Verb::TauriSurfaceVerbEnum,
) -> Result<i32, String> {
	match Operation {
		Verb::TauriSurfaceVerbEnum::Generate { Check } => Generate(Root, Check),

		Verb::TauriSurfaceVerbEnum::Verify => Ok(Verify(Root)),

		Verb::TauriSurfaceVerbEnum::Certificate { Out } => {
			Certificate(Root, Out)
		},
	}
}

/// Emit the shared Deriver certificate for the Tauri surface domain.
fn Certificate(
	Root: &std::path::Path,
	Out: Option<std::path::PathBuf>,
) -> Result<i32, String> {
	let Outcome = match crate::Tools::Derive::DeriveTauriSurface(Root) {
		Ok(Outcome) => Outcome,

		Err(Cause) => {
			eprintln!("error: {Cause:?}");

			return Ok(1);
		},
	};

	let Text = Hosted::Provenance::Emit::JSON(&Outcome.Certificate)
		.map_err(|Cause| format!("certificate serialisation: {Cause}"))?;

	match Out {
		Some(Path) => {
			Hosted::File::WriteChanged::Fn(&Path, &Text)
				.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			println!("wrote {}", Path.display());
		},

		None => print!("{Text}"),
	}

	Ok(0)
}

/// Render the artefacts, write changed ones (or report stale ones under
/// `Check`), and return the exit code.
fn Generate(Root: &std::path::Path, Check: bool) -> Result<i32, String> {
	let Rendered = RenderArtifacts(Root)?;

	let mut Changed = 0usize;

	for (RelativePath, Text) in &Rendered.Files {
		let AbsolutePath = Root.join(RelativePath);

		if Hosted::Scan::File::Text(&AbsolutePath).ok().as_deref()
			== Some(Text.as_str())
		{
			println!("unchanged {RelativePath}");

			continue;
		}

		Changed += 1;

		if Check {
			eprintln!("stale {RelativePath}");

			continue;
		}

		::Runtime::Project::Fn(&AbsolutePath, Text)?;

		let _ = Hosted::Scan::Cache::Note_Write(Root, &[AbsolutePath.clone()]);

		println!("wrote {RelativePath}");
	}

	let Required =
		Rendered.Required.keys().cloned().collect::<Vec<_>>().join(", ");

	println!(
		"registered commands: {}; required webview permissions: {Required}",
		Rendered.Commands.len()
	);

	if Check && Changed > 0 {
		eprintln!("{Changed} artifact(s) stale; run `{REGENERATE_COMMAND}`");

		return Ok(1);
	}

	Ok(0)
}

/// Print the standalone `TauriSurface Verify` report and return its exit code.
fn Verify(Root: &std::path::Path) -> i32 {
	let Validated = ValidateRepository(Root);

	println!("Tauri surface validation");

	println!(
		"  registered commands: {} ({} unique wire names)",
		Validated.RegisteredCommands, Validated.RegisteredWireNames
	);

	println!(
		"  required webview permissions: {}",
		match Validated.RequiredWebviewPermissions.is_empty() {
			true => String::from("(none)"),

			false => Validated.RequiredWebviewPermissions.join(", "),
		}
	);

	println!("  static MIME rows: {}", Validated.MIMERows);

	println!(
		"  profile security projections: {} profiles, {} distinct surfaces",
		Validated.ProfileCount, Validated.ProfileSurfaces
	);

	for Warning in &Validated.Warnings {
		println!("warning: {Warning}");
	}

	for Error in &Validated.Errors {
		eprintln!("error: {Error}");
	}

	if Validated.Errors.is_empty() {
		println!("OK");

		0
	} else {
		eprintln!("FAILED: {} error(s)", Validated.Errors.len());

		1
	}
}

/// Render every generated artefact from the repository's current sources.
///
/// # Errors
///
/// Returns a message when a source cannot be read/parsed or a registered
/// handler cannot be resolved to exactly one command definition.
pub fn RenderArtifacts(Root: &std::path::Path) -> Result<Artifacts, String> {
	Hosted::Scan::Cache::Bind(Root);

	let Descriptor = ReadDescriptor(Root)?;

	let Commands =
		ResolveRegisteredCommands(Root, &Descriptor.Command_Sources)?;

	let Required =
		DeriveRequiredPermissions(Root, &Descriptor.Webview_Sources)?;

	let AllowedCommands = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let BaseConfig = ::ToolsCore::TauriConfig::ReadBase(Root)?;

	let Csp = BaseConfig
		.pointer("/app/security/csp")
		.cloned()
		.unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

	let mut Files: Vec<(String, String)> = Vec::new();

	Files.push((PERMISSIONS.to_string(), RenderPermissionsTOML(&Commands)));

	let mut Capabilities: BBTreeMap<String, Capability> = BBTreeMap::new();

	let RequiredPermissions =
		Required.keys().cloned().collect::<BBTreeSet<_>>();

	for (Name, Policy) in &Descriptor.Capabilities {
		let Capability = BuildCapability(Name, Policy, &RequiredPermissions);

		let JSON = RenderCapabilityJSON(&Capability)?;

		Files.push((format!("{CAPABILITIES_DIR}/{Name}.json"), JSON));

		Capabilities.insert(Name.clone(), Capability);
	}

	let BaseCspPairs = CspPairs(&Csp);

	if let Some(Primary) =
		Capabilities.get("default").or_else(|| Capabilities.values().next())
	{
		Files.push((
			GENERATED_SECURITY.to_string(),
			RenderTauriSecurityRust(Primary, &AllowedCommands, &BaseCspPairs),
		));
	}

	// Additive per-profile projection: the aggregate `default` artifacts above
	// keep their historical bytes; every resolved profile gets its own
	// least-privilege capability, permission aggregate and typed table row.
	let Configs = ::ToolsCore::TauriConfig::Configs::Read(Root);

	let ReleaseCsp =
		Configs.ProdCsp().filter(|Each| !Each.is_null()).map(CspPairs);

	let ResolvedProfiles = ResolvedProfileFeatures(Root)?;

	let Profiles = ProjectProfiles(
		&ResolvedProfiles,
		&Commands,
		&Required,
		&PrimaryPolicy(&Descriptor),
		&BaseCspPairs,
		ReleaseCsp.as_deref(),
	)?;

	for Projection in &Profiles {
		Files.push((
			format!("{PROFILE_PERMISSIONS_DIR}/{}.toml", Projection.Profile),
			Projection.PermissionTOML.clone(),
		));
	}

	Files.push((
		GENERATED_SECURITY_PROFILES.to_string(),
		RenderSecurityProfilesRust(&Profiles),
	));

	let Base = Artifacts { Files, Commands, Required, Descriptor, Profiles };

	let Manifest = ManifestFrom(Root, &Base)?;

	let mut Files = Base.Files;

	let CertificateText = RenderCertificate(Root, &Files, &Manifest)?;

	Files.push((CERTIFICATE.to_string(), CertificateText));

	Ok(Artifacts {
		Files,
		Commands: Base.Commands,
		Required: Base.Required,
		Descriptor: Base.Descriptor,
		Profiles: Base.Profiles,
	})
}

/// Read and parse the Tauri security descriptor through the persistent parsed
/// metadata cache (the single JSON descriptor read for the whole tool).
fn ReadDescriptor(Root: &std::path::Path) -> Result<Descriptor, String> {
	let Parsed = Hosted::Scan::File::Parsed::<Result<Descriptor, String>>(
		"tauri-descriptor",
		&Root.join(DESCRIPTOR),
		|Text| {
			serde_json::from_str::<Descriptor>(Text).map_err(|Cause| {
				format!("{DESCRIPTOR}: invalid JSON ({Cause})")
			})
		},
	)
	.map_err(|Cause| format!("{DESCRIPTOR}: {Cause}"))?;

	match Parsed.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

/// Read and parse one JSON file through the persistent parsed metadata cache.
fn ReadJSON(Path: &std::path::Path) -> Result<serde_json::Value, String> {
	let Parsed =
		Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
			"tauri-json",
			Path,
			|Text| {
				serde_json::from_str(Text).map_err(|Cause| {
					format!("{}: invalid JSON ({Cause})", Path.display())
				})
			},
		)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	match Parsed.as_ref() {
		Ok(Value) => Ok(Value.clone()),

		Err(Why) => Err(Why.clone()),
	}
}

/// Render one capability as tab-indented JSON with a trailing newline.
fn RenderCapabilityJSON(Capability: &Capability) -> Result<String, String> {
	use serde::Serialize;

	let mut Buffer: Vec<u8> = Vec::new();

	let mut Serializer = serde_json::Serializer::with_formatter(
		&mut Buffer,
		serde_json::ser::PrettyFormatter::with_indent(b"\t"),
	);

	Capability
		.serialize(&mut Serializer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	let mut Text = String::from_utf8(Buffer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

/// Extract directive -> joined value pairs from a CSP object.
fn CspPairs(Csp: &serde_json::Value) -> Vec<(String, String)> {
	let mut Pairs = Vec::new();

	if let Some(Object) = Csp.as_object() {
		for (Directive, Raw) in Object {
			Pairs.push((
				Directive.clone(),
				match Raw {
					serde_json::Value::String(Text) => Text.clone(),

					serde_json::Value::Array(Items) => {
						Items
							.iter()
							.map(|Each| {
								match Each {
									serde_json::Value::String(Text) => {
										Text.clone()
									},

									Other => Other.to_string(),
								}
							})
							.collect::<Vec<_>>()
							.join(" ")
					},

					Other => Other.to_string(),
				},
			));
		}
	}

	Pairs
}

/// Render the generated app-permission TOML from the registered commands.
pub fn RenderPermissionsTOML(Commands: &[RegisteredCommand]) -> String {
	let WireNames = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let mut Lines:Vec<String> = vec![
		"# Mountain app-level Tauri command permissions.".to_string(),
		"#".to_string(),
		"# GENERATED FILE - do not edit by hand. Regenerate with:".to_string(),
		format!("#   {REGENERATE_COMMAND}"),
		"#".to_string(),
		"# Source of truth: the `generate_handler![...]` block in".to_string(),
		"# `Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs`."
			.to_string(),
		"# The generator resolves each registered handler to its `#[tauri::command]`"
			.to_string(),
		"# definition and uses the wire name (`rename = \"...\"` when present, the"
			.to_string(),
		"# Rust fn name otherwise). `#[cfg(feature = ...)]`-gated handlers are listed"
			.to_string(),
		"# unconditionally: an allow entry for a command absent from the current"
			.to_string(),
		"# build is inert, and listing it keeps feature-enabled builds working."
			.to_string(),
		"# Tauri's ACL matches wire names verbatim (`commands.allow`)."
			.to_string(),
		"#".to_string(),
		"# The aggregate `default` permission set is what `capabilities/default.json`"
			.to_string(),
		"# references via the bare \"default\" entry.".to_string(),
		"".to_string(),
		"[default]".to_string(),
		"description = \"Allow every Mountain app-defined Tauri command from any window served by the localhost plugin.\""
			.to_string(),
		"permissions = [\"allow-mountain-commands\"]".to_string(),
		"".to_string(),
		"[[permission]]".to_string(),
		"identifier = \"allow-mountain-commands\"".to_string(),
		"description = \"Aggregate allow-list for every #[tauri::command] registered by Mountain; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs.\""
			.to_string(),
		"commands.allow = [".to_string(),
	];

	for Name in &WireNames {
		Lines.push(format!("\t\"{Name}\","));
	}

	Lines.push("]".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

/// Parse the aggregate permission TOML into its identifiers, `commands.allow`
/// entries and `[default]` permissions.
///
/// # Errors
///
/// Returns the TOML parser message when the text is not valid TOML.
pub fn ParsePermissionsTOML(Text: &str) -> Result<ParsedPermissions, String> {
	let Value: toml::Value =
		toml::from_str(Text).map_err(|Cause| Cause.to_string())?;

	let mut Parsed = ParsedPermissions::default();

	if let Some(Permission) = Value.get("permission") {
		match Permission {
			toml::Value::Array(Items) => {
				for Item in Items {
					CollectPermissionEntry(Item, &mut Parsed);
				}
			},

			Other => CollectPermissionEntry(Other, &mut Parsed),
		}
	}

	if let Some(Identifier) =
		Value.get("identifier").and_then(|Each| Each.as_str())
	{
		Parsed.Identifiers.push(Identifier.to_string());
	}

	if let Some(Default) = Value.get("default") {
		if let Some(Permissions) =
			Default.get("permissions").and_then(|Each| Each.as_array())
		{
			for Permission in Permissions {
				if let Some(Text) = Permission.as_str() {
					Parsed.AggregatePermissions.push(Text.to_string());
				}
			}
		}
	}

	Ok(Parsed)
}

/// Collect one `[[permission]]` / `[permission]` entry into `Parsed`.
fn CollectPermissionEntry(Entry: &toml::Value, Parsed: &mut ParsedPermissions) {
	if let Some(Identifier) =
		Entry.get("identifier").and_then(|Each| Each.as_str())
	{
		Parsed.Identifiers.push(Identifier.to_string());
	}

	if let Some(Allow) = Entry
		.get("commands")
		.and_then(|Each| Each.get("allow"))
		.and_then(|Each| Each.as_array())
	{
		for Item in Allow {
			if let Some(Text) = Item.as_str() {
				Parsed.Allow.push(Text.to_string());
			}
		}
	}
}

/// Parse one vendored Tauri permission `reference.md` for a namespace.
pub fn ParsePermissionReference(
	Text: &str,

	Namespace: &str,
) -> PermissionReference {
	let mut Identifiers = BBTreeSet::new();

	Identifiers.insert(format!("{Namespace}:default"));

	let Backtick = Hosted::Regex::Compile::Fn(r"`([^`\n]+)`")
		.expect("backtick regex is valid");

	for Capture in Backtick.captures_iter(Text) {
		let Identifier = Capture[1].trim();

		if Identifier.starts_with(&format!("{Namespace}:")) {
			Identifiers.insert(Identifier.to_string());
		}
	}

	let DefaultSection = match Text.find("## Permission Table") {
		Some(Index) => &Text[..Index],

		None => Text,
	};

	let Bullet = Hosted::Regex::Compile::Fn(r"(?m)^\s*[-*]\s*`([^`]+)`")
		.expect("bullet regex is valid");

	let mut DefaultIncludes = Vec::new();

	for Capture in Bullet.captures_iter(DefaultSection) {
		let Raw = Capture[1].trim();

		DefaultIncludes.push(match Raw.contains(':') {
			true => Raw.to_string(),

			false => format!("{Namespace}:{Raw}"),
		});
	}

	PermissionReference {
		Namespace: Namespace.to_string(),

		Identifiers,

		DefaultIncludes,
	}
}

/// Load the vendored core/plugin permission references plus Mountain's app
/// permissions.
pub fn LoadPermissionCatalog(Root: &std::path::Path) -> PermissionCatalog {
	Hosted::Scan::Cache::Bind(Root);

	let mut Catalog = PermissionCatalog::default();

	let CoreRoot = Root.join(CORE_PERMISSIONS);

	for Entry in Hosted::Walk::Entries::Fn(&CoreRoot) {
		let Some(Name) =
			Entry.file_name().and_then(|Each| Each.to_str().map(String::from))
		else {
			continue;
		};

		let Namespace = format!("core:{Name}");

		let Reference = Entry.join("autogenerated").join("reference.md");

		if let Ok(Parsed) = Hosted::Scan::File::Parsed::<PermissionReference>(
			"tauri-permission-reference",
			&Reference,
			|Text| ParsePermissionReference(Text, &Namespace),
		) {
			Catalog.Namespaces.insert(Namespace.clone(), (*Parsed).clone());
		}
	}

	let PluginRoot = Root.join(PLUGIN_PERMISSIONS);

	for Entry in Hosted::Walk::Entries::Fn(&PluginRoot) {
		let Some(Name) =
			Entry.file_name().and_then(|Each| Each.to_str().map(String::from))
		else {
			continue;
		};

		let Reference = Entry
			.join("permissions")
			.join("autogenerated")
			.join("reference.md");

		if let Ok(Parsed) = Hosted::Scan::File::Parsed::<PermissionReference>(
			"tauri-permission-reference",
			&Reference,
			|Text| ParsePermissionReference(Text, &Name),
		) {
			Catalog.Namespaces.insert(Name.clone(), (*Parsed).clone());
		}
	}

	let PermissionsRoot = Root.join("Element/Mountain/permissions");

	// Tauri discovers app permissions with the recursive `permissions/**/*`
	// pattern, so the catalog must include the per-profile files under
	// `permissions/profiles/` too (in deterministic path order).
	for Path in PermissionTOMLFiles(&PermissionsRoot) {
		let Scanned = Hosted::Scan::File::Parsed::<
			Result<(ParsedPermissions, bool), String>,
		>("tauri-permissions-toml", &Path, |Text| {
			let Parsed = ParsePermissionsTOML(Text)?;

			let Has_Default =
				Text.lines().any(|Line| Line.trim() == "[default]");

			Ok((Parsed, Has_Default))
		});

		let Ok(Scanned) = Scanned else {
			continue;
		};

		let (Parsed, Has_Default) = match Scanned.as_ref() {
			Ok(Value) => Value.clone(),

			Err(_) => continue,
		};

		for Identifier in Parsed.Identifiers {
			Catalog.App.insert(Identifier);
		}

		if Has_Default {
			Catalog.App.insert("default".to_string());
		}
	}

	Catalog
}

/// Every `.toml` file below `Directory`, sorted by path, matching Tauri's
/// recursive `permissions/**/*` app-permission discovery.
fn PermissionTOMLFiles(Directory: &std::path::Path) -> Vec<std::path::PathBuf> {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["toml"],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Hosted::Scan::Files::Fn(Directory, &Options)
}

/// Split a permission identifier into its namespace and local name.
pub fn ClassifyPermission(Permission: &str) -> Option<ClassifiedPermission> {
	if Permission.starts_with("core:") {
		let Parts = Permission.split(':').collect::<Vec<_>>();

		if Parts.len() < 3 {
			return None;
		}

		return Some(ClassifiedPermission {
			Namespace: Some(format!("{}:{}", Parts[0], Parts[1])),

			Local: Parts[2..].join(":"),

			Core: true,
		});
	}

	if let Some((Namespace, Local)) = Permission.split_once(':') {
		return Some(ClassifiedPermission {
			Namespace: Some(Namespace.to_string()),

			Local: Local.to_string(),

			Core: false,
		});
	}

	Some(ClassifiedPermission {
		Namespace: None,

		Local: Permission.to_string(),

		Core: false,
	})
}

/// Validate one capability permission list against the catalog.
pub fn ValidateCapabilityPermissions(
	Permissions: &[String],

	Catalog: &PermissionCatalog,
) -> PermissionValidation {
	let mut Errors = Vec::new();

	let mut Redundant = Vec::new();

	let mut Seen = BBTreeSet::new();

	let mut Expanded: Vec<(String, BBTreeSet<String>)> = Vec::new();

	for Permission in Permissions {
		if Seen.contains(Permission) {
			Errors.push(format!("duplicate permission \"{Permission}\""));
		}

		Seen.insert(Permission.clone());

		let Some(Classified) = ClassifyPermission(Permission) else {
			Errors.push(format!("malformed permission \"{Permission}\""));

			continue;
		};

		match &Classified.Namespace {
			None => {
				if !Catalog.App.contains(&Classified.Local) {
					Errors.push(format!(
						"unknown app permission \"{Permission}\""
					));
				}

				continue;
			},

			Some(Namespace) => {
				let Some(Reference) = Catalog.Namespaces.get(Namespace) else {
					Errors.push(format!(
						"unknown permission namespace \"{Namespace}\" in \"{Permission}\""
					));

					continue;
				};

				if !Reference.Identifiers.contains(Permission) {
					Errors.push(format!("unknown permission \"{Permission}\""));

					continue;
				}

				if Classified.Local == "default" {
					Expanded.push((
						Permission.clone(),
						Reference
							.DefaultIncludes
							.iter()
							.cloned()
							.collect::<BBTreeSet<_>>(),
					));
				}
			},
		}
	}

	for Permission in Permissions {
		for (Aggregate, Members) in &Expanded {
			if Permission != Aggregate && Members.contains(Permission) {
				Redundant.push(RedundantGrant {
					Permission: Permission.clone(),

					Aggregate: Aggregate.clone(),
				});
			}
		}
	}

	PermissionValidation { Errors, Redundant }
}

/// The permission identifier for one plugin command.
fn PermissionFor(Plugin: &str, Command: &str) -> String {
	let Kebab = Command.replace('_', "-");

	match CORE_PLUGINS.contains(&Plugin) {
		true => format!("core:{Plugin}:allow-{Kebab}"),

		false => format!("{Plugin}:allow-{Kebab}"),
	}
}

/// Scan one authored source file for Tauri webview API usage, calling
/// `Add(Permission, Reason)` for every plugin command it requires.
///
/// # Errors
///
/// Returns a message on an `@tauri-apps/api/*` module the model does not
/// classify, so new usage is reviewed instead of silently under-granted.
pub fn ScanWebviewSource(
	Source: &str,

	File: &str,

	Add: &mut dyn FnMut(String, String),
) -> Result<(), String> {
	let APIImport =
		Hosted::Regex::Compile::Fn(r#"["']@tauri-apps/api/([a-z0-9-]+)["']"#)
			.expect("api import regex is valid");

	for Capture in APIImport.captures_iter(Source) {
		match &Capture[1] {
			"core" => continue,

			"event" => {
				Add(
					PermissionFor("event", "listen"),
					format!("{File}: @tauri-apps/api/event"),
				);

				Add(
					PermissionFor("event", "unlisten"),
					format!("{File}: @tauri-apps/api/event"),
				);

				Add(
					PermissionFor("event", "emit"),
					format!("{File}: @tauri-apps/api/event"),
				);

				if Hosted::Regex::Compile::Fn(r"\bemitTo\b|\bemit_to\b")
					.expect("emitTo regex is valid")
					.is_match(Source)
				{
					Add(
						PermissionFor("event", "emit_to"),
						format!("{File}: @tauri-apps/api/event emitTo"),
					);
				}

				continue;
			},

			Other => {
				return Err(format!(
					"{File}: unclassified Tauri API import \"@tauri-apps/api/{Other}\"; extend Maintain Tools TauriSurface before granting permissions"
				));
			},
		}
	}

	let PluginCall =
		Hosted::Regex::Compile::Fn(r"plugin:([a-z0-9-]+)\|([a-z0-9_]+)")
			.expect("plugin call regex is valid");

	for Capture in PluginCall.captures_iter(Source) {
		Add(
			PermissionFor(&Capture[1], &Capture[2]),
			format!("{File}: {}", &Capture[0]),
		);
	}

	if Source.contains("data-tauri-drag-region") {
		Add(
			PermissionFor("window", "start_dragging"),
			format!("{File}: data-tauri-drag-region"),
		);

		Add(
			PermissionFor("window", "internal_toggle_maximize"),
			format!("{File}: data-tauri-drag-region"),
		);
	}

	Ok(())
}

/// Derive every webview plugin permission required by authored sources.
///
/// # Errors
///
/// Returns a message when an authored source cannot be read or contains an
/// unclassified Tauri API import.
pub fn DeriveRequiredPermissions(
	Root: &std::path::Path,

	WebviewSources: &[String],
) -> Result<BBTreeMap<String, BBTreeSet<String>>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Required: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for SourceRelative in WebviewSources {
		let SourceRoot = Root.join(SourceRelative);

		if !SourceRoot.exists() {
			continue;
		}

		let Metadata = std::fs::metadata(&SourceRoot)
			.map_err(|Cause| format!("{}: {Cause}", SourceRoot.display()))?;

		let Files = match Metadata.is_dir() {
			true => {
				WalkFiles(&SourceRoot, SOURCE_EXTENSIONS, SKIP_DIRECTORIES)?
			},

			false => vec![SourceRoot],
		};

		for File in Files {
			let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

			let Scanned = Hosted::Scan::File::Parsed::<
				Result<Vec<(String, String)>, String>,
			>("tauri-webview-source", &File, |Text| {
				let mut Pairs: Vec<(String, String)> = Vec::new();

				match ScanWebviewSource(
					Text,
					&Relative,
					&mut |Permission, Reason| {
						Pairs.push((Permission, Reason));
					},
				) {
					Ok(()) => Ok(Pairs),

					Err(Why) => Err(Why),
				}
			})
			.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Pairs = match Scanned.as_ref() {
				Ok(Pairs) => Pairs.clone(),

				Err(Why) => return Err(Why.clone()),
			};

			for (Permission, Reason) in Pairs {
				Required.entry(Permission).or_default().insert(Reason);
			}
		}
	}

	Ok(Required)
}

/// Recursively list files under `Root` with one of `Extensions`, skipping
/// `Skip` directory names and `.test.`/`.spec.` files, in deterministic order
/// through the shared `Hosted::Scan::Files` walker (links followed, errors
/// refused).
fn WalkFiles(
	Root: &std::path::Path,

	Extensions: &[&str],

	Skip: &[&str],
) -> Result<Vec<std::path::PathBuf>, String> {
	let Skip_File =
		|Name: &str| Name.contains(".test.") || Name.contains(".spec.");

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions,

		Suffixes: &[],

		Skip_Directories: Skip,

		Skip_Directory_Prefix: &[],

		Skip_File: Some(&Skip_File),

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: true,
	};

	Hosted::Scan::Files::Try(Root, &Options)
}

/// Render one capability document from the descriptor policy and required
/// webview permissions.
pub fn BuildCapability(
	Name: &str,

	Policy: &CapabilityPolicy,

	RequiredPermissions: &BBTreeSet<String>,
) -> Capability {
	let Permissions = RequiredPermissions
		.iter()
		.cloned()
		.chain(Policy.App_Permissions.iter().cloned())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	Capability {
		Schema: Policy.Schema.clone(),

		Identifier: Name.to_string(),

		Windows: Policy.Windows.clone(),

		Remote: Policy.Remote.clone(),

		Permissions,
	}
}

/// Render the typed Rust table compiled into Mountain from the same facts as
/// the generated TOML/JSON artefacts.
pub fn RenderTauriSecurityRust(
	Capability: &Capability,

	AllowedCommands: &[String],

	Csp: &[(String, String)],
) -> String {
	let mut Lines: Vec<String> = vec![
		"// Generated by Maintain Tools TauriSurface; do not edit.".to_string(),
		"// Sources: Element/Mountain/Configuration/TauriSecurity.json,"
			.to_string(),
		"// generate_handler! registrations in Window/Build.rs, and"
			.to_string(),
		"// app.security.csp in tauri.conf.json.".to_string(),
		"".to_string(),
		"/// Capability identifier emitted to `capabilities/<name>.json`."
			.to_string(),
		"#[allow(dead_code)]".to_string(),
		format!(
			"pub const CAPABILITY_IDENTIFIER: &str = {};",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Capability.Identifier))
		),
		"".to_string(),
		"/// Webview plugin permissions granted by the generated capability."
			.to_string(),
		"#[allow(dead_code)]".to_string(),
		"pub const PERMISSIONS: &[&str] = &[".to_string(),
	];

	for Permission in &Capability.Permissions {
		Lines.push(format!(
			"\t{},",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(Permission))
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Tauri command wire names allowed by `permissions/default.toml`."
			.to_string(),
	);

	Lines.push("#[allow(dead_code)]".to_string());

	Lines.push("pub const ALLOWED_COMMANDS: &[&str] = &[".to_string());

	for Name in AllowedCommands {
		Lines.push(format!(
			"\t{},",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(Name))
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Static Content-Security-Policy directives from `tauri.conf.json`."
			.to_string(),
	);

	Lines.push("#[allow(dead_code)]".to_string());

	Lines.push("pub const CSP: &[(&str, &str)] = &[".to_string());

	for (Directive, Value) in Csp {
		Lines.push(format!(
			"\t({}, {}),",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(Directive)),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(Value))
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

/// Validate one CSP object (directive -> source list or trusted-types names).
pub fn ValidateCsp(
	Csp: &serde_json::Value,

	Label: &str,
) -> (Vec<String>, Vec<String>) {
	let mut Errors = Vec::new();

	let mut Warnings = Vec::new();

	let Some(Object) = Csp.as_object() else {
		return (vec![format!("{Label}: csp must be an object")], Warnings);
	};

	let Keywords = Hosted::Regex::Compile::Fn(
		r"^'(?:self|none|unsafe-inline|unsafe-eval|unsafe-hashes|strict-dynamic|report-sample|wasm-unsafe-eval|unsafe-allow-redirects)'$",
	)
	.expect("CSP keyword regex is valid");

	let HashOrNonce = Hosted::Regex::Compile::Fn(
		r"^'(?:nonce|sha256|sha384|sha512)-[A-Za-z0-9+/=_-]+'$",
	)
	.expect("CSP hash regex is valid");

	let Scheme = Hosted::Regex::Compile::Fn(r"(?i)^[a-z][a-z0-9+.-]*:$")
		.expect("CSP scheme regex is valid");

	let Host = Hosted::Regex::Compile::Fn(
		r"(?i)^(?:[a-z][a-z0-9+.-]*://)?(?:\*\.)?[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?(?::(?:\*|\d{1,5}))?(?:/[^\s]*)?$",
	)
	.expect("CSP host regex is valid");

	for (Directive, Raw) in Object {
		if !CSP_DIRECTIVES.contains(&Directive.as_str()) {
			Errors.push(format!(
				"{Label}: unknown CSP directive \"{Directive}\""
			));
		}

		let Value = match Raw {
			serde_json::Value::String(Text) => Text.clone(),

			serde_json::Value::Array(Items) => {
				if Items.iter().any(|Each| !Each.is_string()) {
					Errors.push(format!(
						"{Label}: directive \"{Directive}\" must be a string or string array"
					));

					continue;
				}

				Items
					.iter()
					.filter_map(|Each| Each.as_str())
					.collect::<Vec<_>>()
					.join(" ")
			},

			_ => {
				Errors.push(format!(
					"{Label}: directive \"{Directive}\" must be a string or string array"
				));

				continue;
			},
		};

		if Directive == "trusted-types" {
			if Value.trim().is_empty() {
				Errors.push(format!("{Label}: trusted-types is empty"));
			}

			continue;
		}

		if Value.trim().is_empty() {
			continue;
		}

		let Tokens = Value.split_whitespace().collect::<Vec<_>>();

		for Token in &Tokens {
			if !Keywords.is_match(Token)
				&& !HashOrNonce.is_match(Token)
				&& !Scheme.is_match(Token)
				&& !Host.is_match(Token)
			{
				Errors.push(format!(
					"{Label}: {Directive} has an unrecognised source \"{Token}\""
				));
			}
		}

		if Directive == "script-src"
			&& Tokens.iter().any(|Each| {
				*Each == "'unsafe-eval'" || *Each == "'unsafe-inline'"
			}) {
			Warnings.push(format!(
				"{Label}: script-src allows 'unsafe-inline'/'unsafe-eval'; required by the prebuilt workbench, keep review explicit"
			));
		}

		if (Directive == "connect-src" || Directive == "img-src")
			&& Tokens.contains(&"https:")
		{
			Warnings
				.push(format!("{Label}: {Directive} allows every https: host"));
		}
	}

	(Errors, Warnings)
}

/// Parse the static extension -> media-type table from `Hosted::MIME`.
///
/// # Errors
///
/// Returns a message when the `ROWS` declaration cannot be located or parsed.
pub fn ParseMIMERows(Source: &str) -> Result<Vec<MIMERow>, String> {
	if let Ok(File) = syn::parse_file(Source) {
		for Item in File.items {
			if let syn::Item::Const(Constant) = Item {
				if Constant.ident == "ROWS" {
					let mut Rows = Vec::new();

					if ExtractMIMEExpr(&Constant.expr, &mut Rows) {
						return Ok(Rows);
					}
				}
			}
		}
	}

	let Declaration = Hosted::Regex::Compile::Fn(
		r"(?s)ROWS\s*:\s*&\[\s*\(\s*&str\s*,\s*&str\s*\)\s*\]\s*=\s*&\[(.*?)\];",
	)
	.expect("MIME declaration regex is valid");

	let Some(Capture) = Declaration.captures(Source) else {
		return Err("Hosted::MIME::FromExtension::ROWS not found".to_string());
	};

	let Pair =
		Hosted::Regex::Compile::Fn(r#"\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)"#)
			.expect("MIME pair regex is valid");

	Ok(Pair
		.captures_iter(&Capture[1])
		.map(|Each| {
			MIMERow {
				Extension: Each[1].to_string(),

				MediaType: Each[2].to_string(),
			}
		})
		.collect())
}

/// Extract `("ext", "type")` rows from the `ROWS` expression.
fn ExtractMIMEExpr(Expr: &syn::Expr, Rows: &mut Vec<MIMERow>) -> bool {
	match Expr {
		syn::Expr::Reference(Reference) => {
			ExtractMIMEExpr(&Reference.expr, Rows)
		},

		syn::Expr::Array(Array) => {
			for Element in &Array.elems {
				let syn::Expr::Tuple(Tuple) = Element else {
					return false;
				};

				if Tuple.elems.len() != 2 {
					return false;
				}

				let Some(syn::Expr::Lit(First)) = Tuple.elems.first() else {
					return false;
				};

				let Some(syn::Expr::Lit(Second)) = Tuple.elems.get(1) else {
					return false;
				};

				let (syn::Lit::Str(Extension), syn::Lit::Str(MediaType)) =
					(&First.lit, &Second.lit)
				else {
					return false;
				};

				Rows.push(MIMERow {
					Extension: Extension.value(),

					MediaType: MediaType.value(),
				});
			}

			true
		},

		_ => false,
	}
}

/// Validate the static MIME table: unique, ASCII-sorted, canonical rows.
pub fn ValidateMIMERows(Rows: &[MIMERow]) -> Vec<String> {
	let mut Errors = Vec::new();

	let mut Seen = BBTreeSet::new();

	let ExtensionRegex = Hosted::Regex::Compile::Fn(r"^[a-z0-9]+$")
		.expect("extension regex is valid");

	let MediaTypeRegex = Hosted::Regex::Compile::Fn(
		r"^[a-z0-9][a-z0-9.+-]*/[a-z0-9][a-z0-9.+-]*(?:;\s*charset=[a-z0-9-]+)?$",
	)
	.expect("media type regex is valid");

	for Row in Rows {
		if !ExtensionRegex.is_match(&Row.Extension) {
			Errors.push(format!(
				"MIME extension \"{}\" must be lowercase alphanumeric",
				Row.Extension
			));
		}

		if !Seen.insert(Row.Extension.clone()) {
			Errors.push(format!(
				"duplicate MIME extension \"{}\"",
				Row.Extension
			));
		}

		if !MediaTypeRegex.is_match(&Row.MediaType) {
			Errors.push(format!(
				"MIME type \"{}\" for \".{}\" is not canonical",
				Row.MediaType, Row.Extension
			));
		}
	}

	let mut Sorted = Rows.to_vec();

	Sorted.sort_by(|Left, Right| Left.Extension.cmp(&Right.Extension));

	if Sorted
		.iter()
		.zip(Rows.iter())
		.any(|(Sorted, Actual)| Sorted.Extension != Actual.Extension)
	{
		Errors.push(
			"MIME rows must be sorted by extension so lookups can binary-search"
				.to_string(),
		);
	}

	Errors
}

/// Whether `URL` is a loopback http(s) pattern.
fn IsLoopbackPattern(URL: &str) -> bool {
	let Pattern = Hosted::Regex::Compile::Fn(
		r"^(https?)://([^/:]+)(?::(?:\*|\d+))?(?:/.*)?$",
	)
	.expect("loopback regex is valid");

	match Pattern.captures(URL) {
		Some(Capture) => LOOPBACK_HOSTS.contains(&&Capture[2]),

		None => false,
	}
}

/// Validate the whole repository. Never panics on a malformed input; every
/// failure is reported in `Errors` or `Warnings`.
pub fn ValidateRepository(Root: &std::path::Path) -> Validation {
	let mut Result = Validation::default();

	let Rendered = match RenderArtifacts(Root) {
		Ok(Rendered) => Rendered,

		Err(Cause) => {
			Result.Errors.push(Cause);

			return Result;
		},
	};

	Result.RegisteredCommands = Rendered.Commands.len();

	Result.RegisteredWireNames = Rendered
		.Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.len();

	Result.RequiredWebviewPermissions =
		Rendered.Required.keys().cloned().collect();

	Result.ProfileCount = Rendered.Profiles.len();

	Result.ProfileSurfaces = DedupeProfileSurfaces(&Rendered.Profiles).0.len();

	// --- App permission file freshness + ACL completeness ---
	let PermissionsText =
		match Hosted::Scan::File::Text(&Root.join(PERMISSIONS)) {
			Ok(Text) => Some(Text),

			Err(Cause) => {
				Result.Errors.push(format!("{PERMISSIONS}: {Cause}"));

				None
			},
		};

	let Parsed = match &PermissionsText {
		Some(Text) => {
			match ParsePermissionsTOML(Text) {
				Ok(Parsed) => Some(Parsed),

				Err(Cause) => {
					Result
						.Errors
						.push(format!("{PERMISSIONS}: invalid TOML ({Cause})"));

					None
				},
			}
		},

		None => None,
	};

	if let Some(Parsed) = &Parsed {
		let Allowed = Parsed.Allow.iter().cloned().collect::<BBTreeSet<_>>();

		let RegisteredWire = Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<BBTreeSet<_>>();

		for Wire in &RegisteredWire {
			if !Allowed.contains(Wire) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: registered command \"{Wire}\" is missing from commands.allow (Tauri ACL will reject it)"
				));
			}
		}

		for Wire in &Allowed {
			if !RegisteredWire.contains(Wire) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: allowed command \"{Wire}\" is not registered by generate_handler!"
				));
			}
		}

		let mut Counts: BBTreeMap<&str, usize> = BBTreeMap::new();

		for Wire in &Parsed.Allow {
			*Counts.entry(Wire.as_str()).or_insert(0) += 1;
		}

		for (Wire, Count) in Counts {
			if Count > 1 {
				Result.Errors.push(format!(
					"{PERMISSIONS}: duplicate commands.allow entry \"{Wire}\""
				));
			}
		}

		for Aggregate in &Parsed.AggregatePermissions {
			if !Parsed.Identifiers.contains(Aggregate) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: [default] references unknown permission \"{Aggregate}\""
				));
			}
		}
	}

	// --- Capabilities: freshness, validity, minimality ---
	let Catalog = LoadPermissionCatalog(Root);

	for (Name, Policy) in &Rendered.Descriptor.Capabilities {
		let RelativePath = format!("{CAPABILITIES_DIR}/{Name}.json");

		let AbsolutePath = Root.join(&RelativePath);

		// Missing and stale artifacts are reported once by
		// `Hosted::Derivation::Drift::Verify_Outputs` below; this loop keeps
		// only the semantic capability/ACL/CSP checks over the committed text.
		if !AbsolutePath.exists() {
			continue;
		}

		let ActualText = match Hosted::Scan::File::Text(&AbsolutePath) {
			Ok(Text) => Text,

			Err(Cause) => {
				Result.Errors.push(format!("{RelativePath}: {Cause}"));

				continue;
			},
		};

		let Actual: serde_json::Value = match serde_json::from_str(&ActualText)
		{
			Ok(Value) => Value,

			Err(Cause) => {
				Result
					.Errors
					.push(format!("{RelativePath}: invalid JSON ({Cause})"));

				continue;
			},
		};

		let ActualIdentifier = Actual
			.get("identifier")
			.map(JsDisplay)
			.unwrap_or_else(|| "undefined".to_string());

		if Actual.get("identifier").and_then(|Each| Each.as_str())
			!= Some(Name.as_str())
		{
			Result.Errors.push(format!(
				"{RelativePath}: identifier \"{ActualIdentifier}\" must equal \"{Name}\""
			));
		}

		if !Actual
			.get("windows")
			.and_then(|Each| Each.as_array())
			.map(|Each| !Each.is_empty())
			.unwrap_or(false)
		{
			Result.Errors.push(format!(
				"{RelativePath}: windows must be a non-empty array"
			));
		}

		let Some(PermissionValues) =
			Actual.get("permissions").and_then(|Each| Each.as_array())
		else {
			Result
				.Errors
				.push(format!("{RelativePath}: permissions must be an array"));

			continue;
		};

		let Permissions = PermissionValues
			.iter()
			.map(|Each| {
				match Each.as_str() {
					Some(Text) => Text.to_string(),

					None => JsDisplay(Each),
				}
			})
			.collect::<Vec<_>>();

		let PermissionResult =
			ValidateCapabilityPermissions(&Permissions, &Catalog);

		for Message in PermissionResult.Errors {
			Result.Errors.push(format!("{RelativePath}: {Message}"));
		}

		for Redundant in PermissionResult.Redundant {
			Result.Errors.push(format!(
				"{RelativePath}: \"{}\" is already implied by \"{}\"; remove the redundant grant",

				Redundant.Permission, Redundant.Aggregate
			));
		}

		let AppPermissions =
			Policy.App_Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		let Granted = Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		for Permission in Rendered.Required.keys() {
			if !Granted.contains(Permission) {
				let Reason = Rendered
					.Required
					.get(Permission)
					.and_then(|Each| Each.iter().next())
					.cloned()
					.unwrap_or_default();

				Result.Errors.push(format!(
					"{RelativePath}: missing \"{Permission}\" required by {Reason}"
				));
			}
		}

		for Permission in &Granted {
			if Rendered.Required.contains_key(Permission)
				|| AppPermissions.contains(Permission)
			{
				continue;
			}

			Result.Errors.push(format!(
				"{RelativePath}: unused permission \"{Permission}\" (not required by webview sources or appPermissions)"
			));
		}

		if let Some(URLs) =
			Actual.pointer("/remote/urls").and_then(|Each| Each.as_array())
		{
			for URL in URLs {
				if let Some(URL) = URL.as_str() {
					if !IsLoopbackPattern(URL) {
						Result.Errors.push(format!(
							"{RelativePath}: remote URL \"{URL}\" is not a loopback http(s) pattern"
						));
					}
				}
			}
		}
	}

	if Rendered.Descriptor.Capabilities.is_empty() {
		Result.Errors.push(format!("{DESCRIPTOR}: no capabilities declared"));
	}

	// --- Per-profile projection: least privilege, validity, determinism ---
	//
	// Every projection is checked against the same sources it is rendered
	// from: the registered handlers and their cfg gates, the descriptor's
	// primary policy and the required webview permissions. A profile may never
	// grant a command that is not registered, a gated command whose feature is
	// not enabled, or a permission the webview does not require.
	let RegisteredWire = Rendered
		.Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>();

	let RequiredSet =
		Rendered.Required.keys().cloned().collect::<BBTreeSet<_>>();

	let PrimaryPolicy = PrimaryPolicy(&Rendered.Descriptor);

	let AggregateGranted =
		BuildCapability("default", &PrimaryPolicy, &RequiredSet)
			.Permissions
			.into_iter()
			.collect::<BBTreeSet<_>>();

	let OtherAppPermissions = PrimaryPolicy
		.App_Permissions
		.iter()
		.filter(|Each| Each.as_str() != "default")
		.cloned()
		.collect::<BBTreeSet<_>>();

	let mut ProfileNames = BBTreeSet::new();

	for Projection in &Rendered.Profiles {
		let Label = format!("profile {}", Projection.Profile);

		if Projection.Profile.is_empty() {
			Result
				.Errors
				.push("profile projection: empty profile name".to_string());
		}

		if !ProfileNames.insert(Projection.Profile.clone()) {
			Result
				.Errors
				.push(format!("{Label}: duplicate profile projection row"));
		}

		if Projection.CapabilityIdentifier
			!= ProfileCapabilityIdentifier(&Projection.Profile)
		{
			Result.Errors.push(format!(
				"{Label}: capability identifier \"{}\" must be \"{}\"",
				Projection.CapabilityIdentifier,
				ProfileCapabilityIdentifier(&Projection.Profile)
			));
		}

		if Projection.PermissionIdentifier
			!= ProfilePermissionIdentifier(&Projection.Profile)
		{
			Result.Errors.push(format!(
				"{Label}: permission identifier \"{}\" must be \"{}\"",
				Projection.PermissionIdentifier,
				ProfilePermissionIdentifier(&Projection.Profile)
			));
		}

		if Projection.CapabilityIdentifier == "default"
			|| Projection.PermissionIdentifier == "default"
			|| Projection.PermissionIdentifier == "allow-mountain-commands"
		{
			Result.Errors.push(format!(
				"{Label}: projection must not reuse the aggregate capability or permission identifier"
			));
		}

		let Enabled =
			Projection.Features.iter().cloned().collect::<BBTreeSet<_>>();

		let Expected = CommandsForFeatures(&Rendered.Commands, &Enabled);

		if Projection.AllowedCommands != Expected {
			Result.Errors.push(format!(
				"{Label}: allowed commands are not the exact CommandsForFeatures projection"
			));
		}

		if !Projection.AllowedCommands.windows(2).all(|Pair| Pair[0] < Pair[1])
		{
			Result.Errors.push(format!(
				"{Label}: allowed commands must be sorted and unique"
			));
		}

		for Wire in &Projection.AllowedCommands {
			if !RegisteredWire.contains(Wire) {
				Result.Errors.push(format!(
					"{Label}: allowed command \"{Wire}\" is not registered by generate_handler!"
				));
			}

			if !Expected.contains(Wire) {
				Result.Errors.push(format!(
					"{Label}: allowed command \"{Wire}\" is outside the least-privilege projection"
				));
			}
		}

		for Command in &Rendered.Commands {
			if Command.Cfg.is_empty() {
				if !Projection.AllowedCommands.contains(&Command.Wire) {
					Result.Errors.push(format!(
						"{Label}: ungated registered command \"{}\" is missing from the projection",

						Command.Wire
					));
				}

				continue;
			}

			let Active =
				Command.Cfg.iter().any(|Feature| Enabled.contains(Feature));

			let Listed = Projection.AllowedCommands.contains(&Command.Wire);

			if Active && !Listed {
				Result.Errors.push(format!(
					"{Label}: active gated command \"{}\" is missing from the projection",
					Command.Wire
				));
			}

			if !Active && Listed {
				Result.Errors.push(format!(
					"{Label}: gated command \"{}\" is allowed without enabling any of its features ({})",

					Command.Wire,

					Command.Cfg.join(", ")
				));
			}
		}

		let PermissionResult =
			ValidateCapabilityPermissions(&Projection.Permissions, &Catalog);

		for Message in PermissionResult.Errors {
			Result.Errors.push(format!("{Label}: {Message}"));
		}

		for Redundant in PermissionResult.Redundant {
			Result.Errors.push(format!(
				"{Label}: \"{}\" is already implied by \"{}\"; remove the redundant grant",
				Redundant.Permission, Redundant.Aggregate
			));
		}

		let Granted =
			Projection.Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		for Permission in &RequiredSet {
			if !Granted.contains(Permission) {
				Result.Errors.push(format!(
					"{Label}: missing required webview permission \"{Permission}\""
				));
			}
		}

		if !Granted.contains(&Projection.PermissionIdentifier) {
			Result.Errors.push(format!(
				"{Label}: missing profile command permission \"{}\"",
				Projection.PermissionIdentifier
			));
		}

		for Permission in &Granted {
			if Permission == &Projection.PermissionIdentifier {
				continue;
			}

			if !RequiredSet.contains(Permission)
				&& !OtherAppPermissions.contains(Permission)
			{
				Result.Errors.push(format!(
					"{Label}: unused permission \"{Permission}\" (not required by webview sources or appPermissions)"
				));
			}

			if !AggregateGranted.contains(Permission) {
				Result.Errors.push(format!(
					"{Label}: permission \"{Permission}\" is not granted by the aggregate capability"
				));
			}
		}

		match ParsePermissionsTOML(&Projection.PermissionTOML) {
			Ok(Parsed) => {
				if Parsed.Identifiers
					!= vec![Projection.PermissionIdentifier.clone()]
				{
					Result.Errors.push(format!(
						"{Label}: permission TOML must declare exactly \"{}\"",
						Projection.PermissionIdentifier
					));
				}

				if Parsed.Allow != Projection.AllowedCommands {
					Result.Errors.push(format!(
						"{Label}: permission TOML commands.allow is not the exact projected allow-list"
					));
				}

				if !Parsed.AggregatePermissions.is_empty() {
					Result.Errors.push(format!(
						"{Label}: permission TOML must not declare a [default] aggregate"
					));
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{Label}: permission TOML is invalid ({Cause})"
				));
			},
		}

		match serde_json::from_str::<serde_json::Value>(
			&Projection.CapabilityJSON,
		) {
			Ok(Value) => {
				let Identifier = Value
					.get("identifier")
					.and_then(|Each| Each.as_str())
					.unwrap_or("");

				if Identifier != Projection.CapabilityIdentifier {
					Result.Errors.push(format!(
						"{Label}: capability identifier \"{Identifier}\" must equal \"{}\"",
						Projection.CapabilityIdentifier
					));
				}

				if Value
					.get("permissions")
					.and_then(|Each| Each.as_array())
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Each| Each.as_str().map(String::from))
							.collect::<Vec<_>>()
					})
					.unwrap_or_default()
					!= Projection.Permissions
				{
					Result.Errors.push(format!(
						"{Label}: capability permissions differ from the projected permission list"
					));
				}

				if !Value
					.get("windows")
					.and_then(|Each| Each.as_array())
					.map(|Each| !Each.is_empty())
					.unwrap_or(false)
				{
					Result.Errors.push(format!(
						"{Label}: capability windows must be a non-empty array"
					));
				}

				if let Some(URLs) = Value
					.pointer("/remote/urls")
					.and_then(|Each| Each.as_array())
				{
					for URL in URLs {
						if let Some(URL) = URL.as_str() {
							if !IsLoopbackPattern(URL) {
								Result.Errors.push(format!(
									"{Label}: remote URL \"{URL}\" is not a loopback http(s) pattern"
								));
							}
						}
					}
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{Label}: capability JSON is invalid ({Cause})"
				));
			},
		}

		let mut CspObject = serde_json::Map::new();

		for (Directive, Value) in &Projection.Csp {
			CspObject.insert(
				Directive.clone(),
				serde_json::Value::String(Value.clone()),
			);
		}

		let (CspErrors, _) = ValidateCsp(
			&serde_json::Value::Object(CspObject),
			&format!("{Label} csp"),
		);

		Result.Errors.extend(CspErrors);

		if Projection.Csp.is_empty() {
			Result.Errors.push(format!("{Label}: projected CSP is empty"));
		}
	}

	if Rendered.Profiles.is_empty() {
		Result
			.Errors
			.push("profile projection: no resolved Land profiles".to_string());
	}

	// --- Artifact freshness and certificate verification (one drift owner) ---
	let Artifacts = Rendered
		.Files
		.iter()
		.map(|(Relative, Text)| {
			Hosted::Derivation::Artifact::New(
				std::path::PathBuf::from(Relative),
				Text.clone(),
			)
		})
		.collect::<Vec<_>>();

	let Scopes = [
		CAPABILITIES_DIR,
		"Element/Mountain/permissions",
		"Element/Mountain/Configuration/Generated/Tauri",
	]
	.iter()
	.map(|Each| (*Each).to_string())
	.collect::<Vec<_>>();

	for Finding in Hosted::Derivation::Drift::Verify_Outputs(
		Root,
		&Artifacts,
		&Scopes,
		"tauri-surface artifact",
		REGENERATE_COMMAND,
	) {
		Result.Errors.push(Finding.Detail);
	}

	if let Some((_, CertificateText)) =
		Rendered.Files.iter().find(|(Path, _)| Path == CERTIFICATE)
	{
		match Hosted::Certificate::Parse(CertificateText) {
			Ok(Fresh) => {
				for Finding in
					crate::Validate::Certificate::Verify_Certificate_With(
						Root,

						CERTIFICATE,

						&Fresh,

						&Certificate_Generator(),

						::Generator::Provenance::Digest::Resolve_Certificate_Row(
							&Fresh,

							Root,
						),
					) {
					Result.Errors.push(Finding.Detail);
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{CERTIFICATE}: fresh certificate is invalid ({Cause})"
				));
			},
		}
	}

	// --- CSP across the Tauri config profiles ---
	let Configs = ::ToolsCore::TauriConfig::Configs::Read(Root);

	Result.Errors.extend(Configs.Errors.iter().cloned());

	let BaseConfig = Configs
		.Base
		.clone()
		.unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

	let BaseCsp = Configs.Csp().cloned();

	let MissingCsp = match &BaseCsp {
		Some(serde_json::Value::Null) | None => true,

		Some(_) => false,
	};

	if MissingCsp {
		Result
			.Errors
			.push(format!("{TAURI_CONFIG_BASE}: app.security.csp is missing"));
	} else if let Some(BaseCsp) = &BaseCsp {
		let (Errors, Warnings) = ValidateCsp(BaseCsp, TAURI_CONFIG_BASE);

		Result.Errors.extend(Errors);

		Result.Warnings.extend(Warnings);

		if let Some(DevCsp) = BaseConfig.pointer("/app/security/devCsp") {
			if DevCsp == BaseCsp {
				Result.Warnings.push(format!(
					"{TAURI_CONFIG_BASE}: devCsp duplicates csp exactly; remove devCsp and let dev fall back to csp"
				));
			} else {
				let (Errors, Warnings) =
					ValidateCsp(DevCsp, &format!("{TAURI_CONFIG_BASE} devCsp"));

				Result.Errors.extend(Errors);

				Result.Warnings.extend(Warnings);
			}
		}

		if BaseConfig
			.pointer("/app/security/assetProtocol/enable")
			.and_then(|Each| Each.as_bool())
			== Some(true)
		{
			Result.Warnings.push(format!(
				"{TAURI_CONFIG_BASE}: assetProtocol is enabled; confirm its scope is minimal"
			));
		}

		if BaseConfig
			.pointer("/app/security/dangerousDisableAssetCspModification")
			.and_then(|Each| Each.as_bool())
			== Some(true)
		{
			Result.Warnings.push(format!(
				"{TAURI_CONFIG_BASE}: dangerousDisableAssetCspModification disables Tauri's CSP nonce/hash injection; CSP is static and must stay reviewed"
			));
		}

		let FactPath = Root.join(TAURI_CONFIG_FACT);

		if FactPath.exists() {
			match Store::Upstream::TauriConfig::Read(&FactPath) {
				Ok(Rows) => {
					let mut ByKey: BBTreeMap<String, serde_json::Value> =
						BBTreeMap::new();

					for Row in &Rows {
						ByKey.insert(
							Row.Key.clone(),
							serde_json::Value::String(Row.Value.clone()),
						);
					}

					if let Some(Object) = BaseCsp.as_object() {
						for (Directive, RawValue) in Object {
							let ExpectedValue = match RawValue {
								serde_json::Value::Array(Items) => {
									serde_json::Value::String(
										Items
											.iter()
											.map(|Each| {
												match Each {
													serde_json::Value::String(Text) => {
														Text.clone()
													},

													Other => Other.to_string(),
												}
											})
											.collect::<Vec<_>>()
											.join(" "),
									)
								},

								Other => Other.clone(),
							};

							let FactKey =
								format!("app.security.csp.{Directive}");

							if ByKey.get(&FactKey) != Some(&ExpectedValue) {
								Result.Warnings.push(format!(
										"{TAURI_CONFIG_FACT}: CSP fact \"{FactKey}\" disagrees with {TAURI_CONFIG_BASE}; refresh the Rest tauriConfig fact"
									));
							}
						}
					}

					if Rows
						.iter()
						.any(|Row| Row.Key.starts_with("app.security.devCsp"))
						&& BaseConfig.pointer("/app/security/devCsp").is_none()
					{
						Result.Warnings.push(format!(
								"{TAURI_CONFIG_FACT}: fact still carries app.security.devCsp rows after devCsp was removed from {TAURI_CONFIG_BASE}; refresh the Rest tauriConfig fact"
							));
					}

					Result.TauriConfigFactRows = Some(Rows.len());
				},

				Err(Cause) => {
					Result.Warnings.push(format!(
						"{TAURI_CONFIG_FACT}: cannot cross-check CSP rows ({Cause})"
					));
				},
			}
		}
	}

	for (RelativePath, Config) in [
		(TAURI_CONFIG_PROD, Configs.Prod.as_ref()),
		(TAURI_CONFIG_STORE, Configs.Store.as_ref()),
	] {
		let Some(Config) = Config else {
			continue;
		};

		let Some(Csp) = Config.pointer("/app/security/csp") else {
			continue;
		};

		let (Errors, Warnings) = ValidateCsp(Csp, RelativePath);

		Result.Errors.extend(Errors);

		Result.Warnings.extend(Warnings);

		if BaseCsp.is_some()
			&& !MissingCsp
			&& Csp.is_object()
			&& BaseCsp.as_ref().map(|Each| Each.is_object()).unwrap_or(false)
			&& BaseCsp.as_ref() != Some(Csp)
		{
			Result.Errors.push(format!(
				"{RelativePath}: app.security.csp differs from {TAURI_CONFIG_BASE}; keep one CSP source of truth"
			));
		}
	}

	// --- Static MIME table ---
	let MIMERelative = Rendered
		.Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	match Hosted::Scan::File::Text(&Root.join(&MIMERelative)) {
		Ok(Source) => {
			match ParseMIMERows(&Source) {
				Ok(Rows) => {
					for Message in ValidateMIMERows(&Rows) {
						Result
							.Errors
							.push(format!("{MIMERelative}: {Message}"));
					}

					Result.MIMERows = Rows.len();
				},

				Err(Cause) => {
					Result.Errors.push(format!("{MIMERelative}: {Cause}"));
				},
			}
		},

		Err(Cause) => {
			Result.Errors.push(format!("{MIMERelative}: {Cause}"));
		},
	}

	// --- Generated transport manifest presence (owned by Maintain Codegen) ---
	Result.TransportManifest = Root
		.join("Element/Mountain/Configuration/Generated/Transport/Manifest.rs")
		.exists();

	Result
}

/// Render a JSON value the way JavaScript's `String(value)` would for the
/// values used in diagnostics.
fn JsDisplay(Value: &serde_json::Value) -> String {
	match Value {
		serde_json::Value::String(Text) => Text.clone(),

		serde_json::Value::Null => "null".to_string(),

		serde_json::Value::Bool(Flag) => Flag.to_string(),

		serde_json::Value::Number(Number) => Number.to_string(),

		Other => Other.to_string(),
	}
}

/// Parse the `generate_handler![...]` block into handler entries.
///
/// Uses the one shared syn parser
/// (`ValidateModel::Parse::Extract_Generate_Handler`) for Rust that parses; the
/// regex fallback below keeps the historical behaviour when `syn::parse_file`
/// refuses a source.
///
/// # Errors
///
/// Returns a message when the macro block is missing, unclosed or holds an
/// entry that is not a Rust function path.
pub fn ParseGenerateHandler(Source: &str) -> Result<Vec<HandlerEntry>, String> {
	if let Ok(Some(Shared)) =
		::ValidateModel::Parse::Extract_Generate_Handler(Source)
	{
		return Ok(Shared
			.Entries
			.into_iter()
			.map(|Each| {
				let Cfg = match Each.Cfg.as_deref() {
					Some(Text) => {
						match Text.strip_prefix("feature:") {
							Some(Feature) => vec![Feature.to_string()],

							None => Vec::new(),
						}
					},

					None => Vec::new(),
				};

				HandlerEntry {
					Path: Each.Name.clone(),
					Fn_Name: Each.Name,
					Cfg,
				}
			})
			.collect());
	}

	ParseGenerateHandlerFallback(Source)
}

/// Whether `Name` is a plain ASCII Rust identifier.
fn IsIdentifier(Name: &str) -> bool {
	let mut Chars = Name.chars();

	let Some(First) = Chars.next() else {
		return false;
	};

	if !(First.is_ascii_alphabetic() || First == '_') {
		return false;
	}

	Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}

/// Regex fallback for `generate_handler![...]` when `syn::parse_file` fails.
fn ParseGenerateHandlerFallback(
	Source: &str,
) -> Result<Vec<HandlerEntry>, String> {
	let Some(MarkerIndex) = Source.find("generate_handler![") else {
		return Err("generate_handler![ not found".to_string());
	};

	let Open = Source[MarkerIndex..]
		.find('[')
		.map(|Index| MarkerIndex + Index)
		.ok_or_else(|| "generate_handler![ not found".to_string())?;

	let mut Depth = 0usize;

	let mut Close = None;

	for (Offset, Character) in Source[Open..].char_indices() {
		match Character {
			'[' => Depth += 1,

			']' => {
				Depth -= 1;

				if Depth == 0 {
					Close = Some(Open + Offset);

					break;
				}
			},

			_ => {},
		}
	}

	let Some(Close) = Close else {
		return Err("generate_handler![ is not closed".to_string());
	};

	let Block = &Source[Open + 1..Close];

	let mut Segments = Vec::new();

	let mut Current = String::new();

	let mut Bracket = 0i32;

	let mut Parenthesis = 0i32;

	for Character in Block.chars() {
		match Character {
			'[' => Bracket += 1,

			']' => Bracket -= 1,

			'(' => Parenthesis += 1,

			')' => Parenthesis -= 1,

			_ => {},
		}

		if Character == ',' && Bracket == 0 && Parenthesis == 0 {
			Segments.push(Current.clone());

			Current.clear();
		} else {
			Current.push(Character);
		}
	}

	if !Current.trim().is_empty() {
		Segments.push(Current);
	}

	let Comment = Hosted::Regex::Compile::Fn(r"//[^\n]*")
		.expect("comment regex is valid");

	let CfgRegex = Hosted::Regex::Compile::Fn(
		r#"#\[\s*cfg\s*\(\s*feature\s*=\s*"([^"]+)"\s*\)\s*\]"#,
	)
	.expect("cfg regex is valid");

	let Attribute = Hosted::Regex::Compile::Fn(r"#\[[^\]]*\]")
		.expect("attribute regex is valid");

	let mut Commands = Vec::new();

	for Segment in Segments {
		let mut Text = Comment.replace_all(&Segment, " ").to_string();

		let Cfg = CfgRegex
			.captures_iter(&Text)
			.map(|Each| Each[1].to_string())
			.collect::<Vec<_>>();

		Text = Attribute.replace_all(&Text, " ").trim().to_string();

		if Text.is_empty() {
			continue;
		}

		let Path = Text
			.chars()
			.filter(|Each| !Each.is_whitespace())
			.collect::<String>();

		let Fn_Name = Path.rsplit("::").next().unwrap_or("").to_string();

		if !IsIdentifier(&Fn_Name) {
			return Err(format!(
				"Unrecognised generate_handler! entry: {Text}"
			));
		}

		Commands.push(HandlerEntry { Fn_Name, Path, Cfg });
	}

	Ok(Commands)
}

/// Index every `#[tauri::command]` definition under Mountain's source tree by
/// Rust function name.
pub fn IndexTauriCommands(
	Root: &std::path::Path,

	SourceRoot: &std::path::Path,
) -> Result<BBTreeMap<String, Vec<CommandDefinition>>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Index: BBTreeMap<String, Vec<CommandDefinition>> = BBTreeMap::new();

	let Files = WalkFiles(
		SourceRoot,
		&["rs"],
		&["Generated", "Test", "Documentation", "Target"],
	)?;

	let RenameRegex = Hosted::Regex::Compile::Fn(r#"\brename\s*=\s*"([^"]+)""#)
		.expect("rename regex is valid");

	let CommandRegex = Hosted::Regex::Compile::Fn(
		r#"(?s)#\[\s*(?:tauri::)?command(?:\s*\(([^)]*)\))?\s*\]\s*(?:(?:///[^\n]*|#\[[^\]]*\])\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"#,
	)
	.expect("command regex is valid");

	for File in Files {
		let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

		let Parsed = Hosted::Scan::File::Parsed::<Vec<(String, String)>>(
			"tauri-command-definitions",
			&File,
			|Text| {
				let mut Definitions: Vec<(String, String)> = Vec::new();

				if let Ok(Parsed) = syn::parse_file(Text) {
					struct Collector {
						Definitions: Vec<(String, String)>,
					}

					impl<'ast> syn::visit::Visit<'ast> for Collector {
						fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
							for Attr in &Node.attrs {
								if !IsCommandAttribute(Attr) {
									continue;
								}

								let Fn_Name = Node.sig.ident.to_string();

								let mut Wire = Fn_Name.clone();

								if matches!(&Attr.meta, syn::Meta::List(_)) {
									let _ = Attr.parse_nested_meta(|Meta| {
										if Meta.path.is_ident("rename") {
											Wire = {
												let Eliminated: syn::LitStr =
													Meta.value()?.parse()?;

												Eliminated
											}
											.value();
										}

										Ok(())
									});
								}

								self.Definitions.push((Fn_Name, Wire));
							}

							syn::visit::visit_item_fn(self, Node);
						}
					}

					let mut Collector = Collector { Definitions: Vec::new() };

					syn::visit::Visit::visit_file(&mut Collector, &Parsed);

					Definitions = Collector.Definitions;
				} else {
					for Capture in CommandRegex.captures_iter(Text) {
						let Fn_Name = Capture[2].to_string();

						let Wire = RenameRegex
							.captures(
								Capture
									.get(1)
									.map(|Each| Each.as_str())
									.unwrap_or(""),
							)
							.map(|Each| Each[1].to_string())
							.unwrap_or_else(|| Fn_Name.clone());

						Definitions.push((Fn_Name, Wire));
					}
				}

				Definitions
			},
		);

		let Ok(Definitions) = Parsed else {
			continue;
		};

		for (Fn_Name, Wire) in Definitions.iter() {
			Index.entry(Fn_Name.clone()).or_default().push(CommandDefinition {
				Wire: Wire.clone(),

				File: Relative.clone(),
			});
		}
	}

	Ok(Index)
}

/// Whether an attribute is `#[command]` or `#[tauri::command(...)]`.
fn IsCommandAttribute(Attr: &syn::Attribute) -> bool {
	let Segments = &Attr.path().segments;

	match Segments.len() {
		1 => Segments[0].ident == "command",

		2 => Segments[0].ident == "tauri" && Segments[1].ident == "command",

		_ => false,
	}
}

/// Resolve every registered handler entry to its wire command name.
///
/// # Errors
///
/// Returns a message when a command source cannot be read, a handler has no
/// `#[tauri::command]` definition, or one handler resolves to conflicting
/// wire names.
pub fn ResolveRegisteredCommands(
	Root: &std::path::Path,

	CommandSources: &[String],
) -> Result<Vec<RegisteredCommand>, String> {
	let Index = IndexTauriCommands(Root, &Root.join(MOUNTAIN_SOURCE))?;

	let mut Registered = Vec::new();

	for SourceRelative in CommandSources {
		let Source = Hosted::Scan::File::Text(&Root.join(SourceRelative))
			.map_err(|Cause| format!("{SourceRelative}: {Cause}"))?;

		for Entry in ParseGenerateHandler(&Source)? {
			let Some(Definitions) = Index.get(&Entry.Fn_Name) else {
				return Err(format!(
					"{SourceRelative}: no #[tauri::command] definition found for registered handler {}",
					Entry.Fn_Name
				));
			};

			if Definitions.is_empty() {
				return Err(format!(
					"{SourceRelative}: no #[tauri::command] definition found for registered handler {}",
					Entry.Fn_Name
				));
			}

			let Wires = Definitions
				.iter()
				.map(|Each| Each.Wire.clone())
				.collect::<BBTreeSet<_>>();

			if Wires.len() != 1 {
				return Err(format!(
					"{SourceRelative}: handler {} resolves to conflicting wire names: {}",
					Entry.Fn_Name,
					Wires.into_iter().collect::<Vec<_>>().join(", ")
				));
			}

			Registered.push(RegisteredCommand {
				Fn_Name: Entry.Fn_Name,

				Wire: Wires.into_iter().next().unwrap_or_default(),

				Cfg: Entry.Cfg,

				Path: Entry.Path,
			});
		}
	}

	Ok(Registered)
}

/// The wire names allowed for one feature/profile selection.
///
/// Ungated handlers are always included; a `#[cfg(feature = "...")]`-gated
/// handler is included when at least one of its feature names is in
/// `EnabledFeatures`. `RenderArtifacts` still lists every gated handler
/// unconditionally (an inert allow entry for absent commands), so callers that
/// want a profile-exact ACL projection can reuse this function instead of
/// re-parsing the registration block.
pub fn CommandsForFeatures(
	Commands: &[RegisteredCommand],

	EnabledFeatures: &BBTreeSet<String>,
) -> Vec<String> {
	Commands
		.iter()
		.filter(|Each| {
			Each.Cfg.is_empty()
				|| Each
					.Cfg
					.iter()
					.any(|Feature| EnabledFeatures.contains(Feature))
		})
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect()
}

/// Canonical resolved feature set of every Land profile, in profile-name
/// order: `(profile name, Cargo profile, sorted unique Mountain features)`.
///
/// Consumes the one feature/capability graph
/// `crate::FeatureCore::Resolve::All(Root)`: each typed `FeatureSnapshot`
/// already carries the effective `CargoFeatures` (Cargo default members,
/// raw profile features, tier-derived features and the Air sidecar projection,
/// expanded through the registry `Requires` closure - `FeatureCore` implies
/// the five route gates, so `#[cfg(feature = "Route*")]` handlers such as
/// `MountainChannelFrame` are included exactly when Cargo compiles them).
/// This module never re-joins `Template::Profiles::Resolve` with
/// `CodegenTier::Output::Tier::CargoFeatures` and keeps no second profile
/// table.
///
/// # Errors
///
/// Returns a message naming the source when the FeatureCore graph cannot be
/// resolved (workspace configuration, route pairings or a profile environment).
pub fn ResolvedProfileFeatures(
	Root: &std::path::Path,
) -> Result<Vec<(String, String, Vec<String>)>, String> {
	let Snapshots = crate::FeatureCore::Resolve::All(Root)?;

	let mut Out: Vec<(String, String, Vec<String>)> =
		Vec::with_capacity(Snapshots.len());

	for Snapshot in Snapshots {
		let mut Features = Snapshot.CargoFeatures;

		Features.sort();

		Features.dedup();

		Out.push((Snapshot.Profile, Snapshot.CargoProfile, Features));
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}

/// Capability identifier of one profile-exact capability.
pub fn ProfileCapabilityIdentifier(Profile: &str) -> String {
	format!("{PROFILE_CAPABILITY_PREFIX}{Profile}")
}

/// App permission identifier of one profile-exact command aggregate.
pub fn ProfilePermissionIdentifier(Profile: &str) -> String {
	format!("{PROFILE_PERMISSION_PREFIX}{Profile}")
}

/// Render the app permission TOML for one profile's projected allow-list.
///
/// The file defines only `[[permission]]` (no `[default]` aggregate, which
/// remains owned by `permissions/default.toml`), so the grant is inert until
/// the profile capability references `allow-mountain-commands-<profile>`.
pub fn RenderProfilePermissionsTOML(
	Profile: &str,

	AllowedCommands: &[String],
) -> String {
	let Identifier = ProfilePermissionIdentifier(Profile);

	let mut WireNames = AllowedCommands.to_vec();

	WireNames.sort();

	WireNames.dedup();

	let mut Lines:Vec<String> = vec![
		format!("# Mountain app-level Tauri command permissions for profile `{Profile}`."),

		"#".to_string(),

		"# GENERATED FILE - do not edit by hand. Regenerate with:".to_string(),

		format!("#   {REGENERATE_COMMAND}"),

		"#".to_string(),

		"# Profile-exact projection: only application commands registered by".to_string(),

		"# `generate_handler!` and active under this profile's resolved Cargo".to_string(),

		"# features are listed. The opt-in profile capability references this".to_string(),

		"# identifier directly; the aggregate `default` permission is unchanged.".to_string(),

		"".to_string(),

		"[[permission]]".to_string(),

		format!("identifier = \"{Identifier}\""),

		format!(
			"description = \"Profile-exact allow-list for #[tauri::command] handlers active under the `{Profile}` Mountain feature set; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs.\""
		),

		"commands.allow = [".to_string(),
	];

	for Name in &WireNames {
		Lines.push(format!("\t\"{Name}\","));
	}

	Lines.push("]".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

/// Render the profile-exact capability for one profile: the primary
/// descriptor policy's windows/remote/schema, the required webview
/// permissions and the profile-scoped command aggregate.
pub fn BuildProfileCapability(
	Profile: &str,

	Policy: &CapabilityPolicy,

	RequiredPermissions: &BBTreeSet<String>,
) -> Capability {
	let mut Permissions = RequiredPermissions.clone();

	Permissions.insert(ProfilePermissionIdentifier(Profile));

	for App in &Policy.App_Permissions {
		if App == "default" {
			continue;
		}

		Permissions.insert(App.clone());
	}

	Capability {
		Schema: Policy.Schema.clone(),

		Identifier: ProfileCapabilityIdentifier(Profile),

		Windows: Policy.Windows.clone(),

		Remote: Policy.Remote.clone(),

		Permissions: Permissions.into_iter().collect(),
	}
}

/// Collapse profile projections onto deduplicated surfaces, in first-profile
/// order; returns the surface table and the surface index of every profile.
pub fn DedupeProfileSurfaces(
	Profiles: &[ProfileProjection],
) -> (Vec<ProfileSurface>, Vec<usize>) {
	let mut Surfaces: Vec<ProfileSurface> = Vec::new();

	let mut Indices: Vec<usize> = Vec::with_capacity(Profiles.len());

	for Projection in Profiles {
		let Surface = ProfileSurface {
			Permissions: Projection
				.Permissions
				.iter()
				.filter(|Each| **Each != Projection.PermissionIdentifier)
				.cloned()
				.collect(),

			AllowedCommands: Projection.AllowedCommands.clone(),

			Csp: Projection.Csp.clone(),
		};

		let Index = match Surfaces.iter().position(|Each| Each == &Surface) {
			Some(Index) => Index,

			None => {
				Surfaces.push(Surface);

				Surfaces.len() - 1
			},
		};

		Indices.push(Index);
	}

	(Surfaces, Indices)
}

/// Render the typed profile-indexed Rust table compiled into Mountain from
/// the same profile projections as the capability/permission artifacts.
pub fn RenderSecurityProfilesRust(Profiles: &[ProfileProjection]) -> String {
	let (Surfaces, Indices) = DedupeProfileSurfaces(Profiles);

	let mut Permission_Sets: Vec<&Vec<String>> = Vec::new();

	let mut Permission_Indices: Vec<usize> = Vec::new();

	let mut Csp_Sets: Vec<&Vec<(String, String)>> = Vec::new();

	let mut Csp_Indices: Vec<usize> = Vec::new();

	let mut Command_Strings: Vec<&str> = Vec::new();

	let mut Command_Columns: Vec<Vec<u16>> = Vec::new();

	let mut Command_Indices: Vec<usize> = Vec::new();

	for Surface in &Surfaces {
		let Permission_Index = match Permission_Sets
			.iter()
			.position(|Each| *Each == &Surface.Permissions)
		{
			Some(Index) => Index,

			None => {
				Permission_Sets.push(&Surface.Permissions);

				Permission_Sets.len() - 1
			},
		};

		Permission_Indices.push(Permission_Index);

		let Csp_Index =
			match Csp_Sets.iter().position(|Each| *Each == &Surface.Csp) {
				Some(Index) => Index,

				None => {
					Csp_Sets.push(&Surface.Csp);

					Csp_Sets.len() - 1
				},
			};

		Csp_Indices.push(Csp_Index);

		let mut Column: Vec<u16> =
			Vec::with_capacity(Surface.AllowedCommands.len());

		for Command in &Surface.AllowedCommands {
			let Command_Index = match Command_Strings
				.iter()
				.position(|Each| *Each == Command.as_str())
			{
				Some(Index) => Index,

				None => {
					Command_Strings.push(Command.as_str());

					Command_Strings.len() - 1
				},
			};

			Column.push(u16::try_from(Command_Index).unwrap_or_else(|_| {
				panic!(
					"profile surface allowed commands exceed u16::MAX entries"
				)
			}));
		}

		let Command_Index =
			match Command_Columns.iter().position(|Each| *Each == Column) {
				Some(Index) => Index,

				None => {
					Command_Columns.push(Column);

					Command_Columns.len() - 1
				},
			};

		Command_Indices.push(Command_Index);
	}

	let mut Lines:Vec<String> = vec![
		"// Generated by Maintain Tools TauriSurface; do not edit.".to_string(),

		"// Sources: resolved Land profile features (FeatureMatrix inputs),".to_string(),

		"// generate_handler! registrations in Window/Build.rs and".to_string(),

		"// app.security.csp in tauri.conf.json.".to_string(),

		"//".to_string(),

		"// Profile-exact projection: a gated handler is listed only for profiles".to_string(),

		"// whose resolved feature set enables its #[cfg(feature = \"...\")] gate.".to_string(),

		"".to_string(),

		"/// One profile-exact Tauri security surface, shared by every profile".to_string(),

		"/// with identical shared grants and command allow-list.".to_string(),

		"/// `Permissions` excludes the profile-scoped command permission; the".to_string(),

		"/// effective capability permissions add the row's `PermissionIdentifier`.".to_string(),

		"#[derive(Debug, Clone, Copy, PartialEq, Eq)]".to_string(),

		"pub struct SecuritySurface {".to_string(),

		"\tpub Permissions: &'static [&'static str],".to_string(),

		"\tpub AllowedCommands: &'static [&'static str],".to_string(),

		"\tpub Csp: &'static [(&'static str, &'static str)],".to_string(),

		"}".to_string(),

		"".to_string(),

		"/// One resolved Land profile: its exact capability/permission identifiers".to_string(),

		"/// and the index of its surface in `SURFACES`.".to_string(),

		"#[derive(Debug, Clone, Copy, PartialEq, Eq)]".to_string(),

		"pub struct ProfileSecurity {".to_string(),

		"\tpub Profile: &'static str,".to_string(),

		"\tpub CapabilityIdentifier: &'static str,".to_string(),

		"\tpub PermissionIdentifier: &'static str,".to_string(),

		"\tpub Surface: usize,".to_string(),

		"}".to_string(),

		"".to_string(),

		format!("/// Number of resolved Land profiles: {}.", Profiles.len()),

		format!("pub const PROFILE_COUNT: usize = {};", Profiles.len()),

		"".to_string(),

		format!("/// Distinct profile surfaces: {}.", Surfaces.len()),

		format!("pub const SURFACE_COUNT: usize = {};", Surfaces.len()),

		"".to_string(),
	];

	for (Index, Permissions) in Permission_Sets.iter().enumerate() {
		Lines.push(format!(
			"/// Shared permissions for profile surface group {Index}."
		));

		Lines.push(format!("const SURFACE_PERMISSIONS_{Index}: &[&str] = &["));

		for Permission in Permissions.iter() {
			Lines.push(format!(
				"\t{},",
				format!("\"{}\"", Hosted::Escape::Rust::Fn(Permission))
			));
		}

		Lines.push("];".to_string());

		Lines.push("".to_string());
	}

	for (Index, Csp) in Csp_Sets.iter().enumerate() {
		Lines.push(format!(
			"/// Shared CSP directives for profile surface group {Index}."
		));

		Lines.push(format!("const SURFACE_CSP_{Index}: &[(&str, &str)] = &["));

		for (Directive, Value) in Csp.iter() {
			Lines.push(format!(
				"\t({}, {}),",
				format!("\"{}\"", Hosted::Escape::Rust::Fn(Directive)),
				format!("\"{}\"", Hosted::Escape::Rust::Fn(Value))
			));
		}

		Lines.push("];".to_string());

		Lines.push("".to_string());
	}

	Lines.push(
		"/// Shared allowed-command strings for the profile surfaces."
			.to_string(),
	);

	Lines.push("const SURFACE_COMMAND_STRINGS: &[&str] = &[".to_string());

	for Command in &Command_Strings {
		Lines.push(format!(
			"\t{},",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(*Command))
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	for (Index, Column) in Command_Columns.iter().enumerate() {
		Lines.push(format!(
			"/// Allowed-command indices for profile surface group {Index}."
		));

		Lines.push(format!(
			"const SURFACE_COMMAND_COLUMNS_{Index}: &[u16] = &["
		));

		for Chunk in Column.chunks(16) {
			let Row: Vec<String> = Chunk.iter().map(u16::to_string).collect();

			Lines.push(format!("\t{},", Row.join(", ")));
		}

		Lines.push("];".to_string());

		Lines.push("".to_string());

		let Count = Column.len();

		Lines.push(format!(
			"const fn Build_Surface_Commands_{Index}() -> [&'static str; {Count}] {{"
		));

		Lines.push(format!("\tlet mut Rows = [\"\"; {Count}];"));

		Lines.push("".to_string());

		Lines.push("\tlet mut Index = 0usize;".to_string());

		Lines.push("".to_string());

		Lines.push(format!("\twhile Index < {Count} {{"));

		Lines.push(format!("\t\tRows[Index] = SURFACE_COMMAND_STRINGS[SURFACE_COMMAND_COLUMNS_{Index}[Index] as usize];"));

		Lines.push("".to_string());

		Lines.push("\t\tIndex += 1;".to_string());

		Lines.push("\t}".to_string());

		Lines.push("".to_string());

		Lines.push("\tRows".to_string());

		Lines.push("}".to_string());

		Lines.push("".to_string());

		Lines.push(format!("const SURFACE_COMMANDS_{Index}: [&'static str; {Count}] = Build_Surface_Commands_{Index}();"));

		Lines.push("".to_string());
	}

	Lines.push(
		"/// Deduplicated profile surfaces, in first-profile order."
			.to_string(),
	);

	Lines.push("pub const SURFACES: &[SecuritySurface] = &[".to_string());

	for (Index, _Surface) in Surfaces.iter().enumerate() {
		Lines.push("\tSecuritySurface {".to_string());

		Lines.push(format!(
			"\t\tPermissions: SURFACE_PERMISSIONS_{},",
			Permission_Indices[Index]
		));

		Lines.push(format!(
			"\t\tAllowedCommands: &SURFACE_COMMANDS_{},",
			Command_Indices[Index]
		));

		Lines.push(format!("\t\tCsp: SURFACE_CSP_{},", Csp_Indices[Index]));

		Lines.push("\t},".to_string());
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Expand one `ProfileSecurity` row per profile, deriving both identifiers from the profile name.".to_string(),
	);

	Lines.push("macro_rules! ProfileSecurityTable {".to_string());

	Lines.push(
		"\t($($Profile:literal => $Surface:literal),* $(,)?) => {".to_string(),
	);

	Lines.push("\t\t&[".to_string());

	Lines.push("\t\t\t$(".to_string());

	Lines.push("\t\t\t\tProfileSecurity {".to_string());

	Lines.push("\t\t\t\t\tProfile: $Profile,".to_string());

	Lines.push(format!(
		"\t\t\t\t\tCapabilityIdentifier: concat!(\"{}\", $Profile),",
		PROFILE_CAPABILITY_PREFIX
	));

	Lines.push(format!(
		"\t\t\t\t\tPermissionIdentifier: concat!(\"{}\", $Profile),",
		PROFILE_PERMISSION_PREFIX
	));

	Lines.push("\t\t\t\t\tSurface: $Surface,".to_string());

	Lines.push("\t\t\t\t},".to_string());

	Lines.push("\t\t\t)*".to_string());

	Lines.push("\t\t]".to_string());

	Lines.push("\t};".to_string());

	Lines.push("}".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Every resolved Land profile, sorted by profile name.".to_string(),
	);

	Lines.push(
		"pub const PROFILES: &[ProfileSecurity] = ProfileSecurityTable!["
			.to_string(),
	);

	for (Projection, Index) in Profiles.iter().zip(Indices.iter()) {
		Lines.push(format!(
			"\t{} => {Index},",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Projection.Profile))
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines
		.push("/// Look up one profile row by exact profile name.".to_string());

	Lines.push("pub fn Row_For_Profile(Name: &str) -> Option<&'static ProfileSecurity> {".to_string());

	Lines.push(
		"\tPROFILES.iter().find(|Each| Each.Profile == Name)".to_string(),
	);

	Lines.push("}".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Look up one profile's surface by exact profile name.".to_string(),
	);

	Lines.push(
		"pub fn For_Profile(Name: &str) -> Option<&'static SecuritySurface> {"
			.to_string(),
	);

	Lines.push(
		"\tRow_For_Profile(Name).and_then(|Each| SURFACES.get(Each.Surface))"
			.to_string(),
	);

	Lines.push("}".to_string());

	Lines.push("".to_string());

	Lines.push(
		"// Every profile row must index an existing surface.".to_string(),
	);

	Lines.push("const _: () = {".to_string());

	Lines.push("\tlet mut Index = 0usize;".to_string());

	Lines.push("\twhile Index < PROFILES.len() {".to_string());

	Lines.push(
		"\t\tassert!(PROFILES[Index].Surface < SURFACES.len());".to_string(),
	);

	Lines.push("\t\tIndex += 1;".to_string());

	Lines.push("\t}".to_string());

	Lines.push("};".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

/// Derive every profile projection from already-resolved surface inputs.
///
/// Pure and deterministic: profile order comes from
/// [`ResolvedProfileFeatures`], commands from [`CommandsForFeatures`], CSP
/// from the caller-selected profile config pairs.
pub fn ProjectProfiles(
	Resolved: &[(String, String, Vec<String>)],

	Commands: &[RegisteredCommand],

	Required: &BBTreeMap<String, BBTreeSet<String>>,

	Policy: &CapabilityPolicy,

	BaseCsp: &[(String, String)],

	ReleaseCsp: Option<&[(String, String)]>,
) -> Result<Vec<ProfileProjection>, String> {
	let RequiredSet = Required.keys().cloned().collect::<BBTreeSet<_>>();

	let mut Projections: Vec<ProfileProjection> =
		Vec::with_capacity(Resolved.len());

	for (Profile, CargoProfile, Features) in Resolved {
		let Enabled = Features.iter().cloned().collect::<BBTreeSet<_>>();

		let AllowedCommands = CommandsForFeatures(Commands, &Enabled);

		let Csp = match (CargoProfile.as_str(), ReleaseCsp) {
			("release", Some(Release)) => Release.to_vec(),

			_ => BaseCsp.to_vec(),
		};

		let Capability = BuildProfileCapability(Profile, Policy, &RequiredSet);

		let CapabilityJSON = RenderCapabilityJSON(&Capability)?;

		let PermissionTOML =
			RenderProfilePermissionsTOML(Profile, &AllowedCommands);

		Projections.push(ProfileProjection {
			Profile: Profile.clone(),
			CargoProfile: CargoProfile.clone(),
			Features: Features.clone(),
			CapabilityIdentifier: Capability.Identifier.clone(),
			PermissionIdentifier: ProfilePermissionIdentifier(Profile),
			Permissions: Capability.Permissions.clone(),
			AllowedCommands,
			Csp,
			CapabilityJSON,
			PermissionTOML,
		});
	}

	Ok(Projections)
}

/// The primary capability policy every profile capability inherits
/// windows/remote/schema from: `default` when present, otherwise the first
/// descriptor capability in key order.
pub fn PrimaryPolicy(Descriptor: &Descriptor) -> CapabilityPolicy {
	Descriptor
		.Capabilities
		.get("default")
		.or_else(|| Descriptor.Capabilities.values().next())
		.cloned()
		.unwrap_or_default()
}

/// Derive the profile-exact projection for one named profile from the
/// repository sources; used by the opt-in build override to inline the active
/// capability without trusting a possibly stale generated file.
///
/// # Errors
///
/// Returns a message when the surface cannot be rendered or the profile is
/// not a resolved Land profile.
pub fn ProfileProjectionFor(
	Root: &std::path::Path,

	Profile: &str,
) -> Result<ProfileProjection, String> {
	let Rendered = RenderArtifacts(Root)?;

	Rendered
		.Profiles
		.into_iter()
		.find(|Each| Each.Profile == Profile)
		.ok_or_else(|| {
			format!(
				"TauriSurface: profile \"{Profile}\" is not a resolved Land profile"
			)
		})
}

/// One generated artefact's digest in a [`SurfaceManifest`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ManifestArtifact {
	/// Repo-relative artefact path.
	pub Path: String,

	/// Lower-case hex SHA-256 of the rendered bytes.
	pub SHA256: String,

	/// Rendered byte length.
	pub Bytes: usize,
}

/// A typed, serialisable manifest of Mountain's derived Tauri surface.
///
/// Reusable by Mountain's build, the shared Deriver and gates: it records the
/// facts derived from the parsed handler registrations, capability descriptor,
/// authored webview sources, CSP and MIME table, plus the SHA-256 of every
/// artefact the generator would write. A build can compare its own derivation
/// with this manifest without reading generated projections. It is carried in
/// memory and embedded in the canonical certificate's `Metadata.Surface`; no
/// `Manifest.json` file is emitted. The one provenance *certificate* shape is
/// `Hosted::Derivation::Certificate`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SurfaceManifest {
	/// Manifest schema identifier.
	pub Schema: String,

	/// The descriptor path the facts were derived from.
	pub Descriptor: String,

	/// Number of registered handlers.
	pub RegisteredCommands: usize,

	/// Number of distinct wire names.
	pub UniqueWireNames: usize,

	/// Wire names of handlers gated by `#[cfg(feature = "...")]`.
	pub GatedCommands: Vec<String>,

	/// Sorted webview permission identifiers derived from authored sources.
	pub RequiredPermissions: Vec<String>,

	/// Capability identifiers emitted by the generator.
	pub Capabilities: Vec<String>,

	/// CSP directive names rendered into the typed Rust table.
	pub CspDirectives: Vec<String>,

	/// Number of resolved Land profiles in the per-profile projection.
	pub ProfileCount: usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces: usize,

	/// One row per resolved profile: identifiers, surface index and counts.
	pub Profiles: Vec<ProfileManifestRow>,

	/// Number of static MIME rows.
	pub MIMERows: usize,

	/// Every generated artefact with its digest and size.
	pub Artifacts: Vec<ManifestArtifact>,
}

/// Derive the typed Tauri surface manifest from the repository's sources.
///
/// # Errors
///
/// Returns the same source/parse errors as [`RenderArtifacts`].
pub fn Manifest(Root: &std::path::Path) -> Result<SurfaceManifest, String> {
	let Rendered = RenderArtifacts(Root)?;

	ManifestFrom(Root, &Rendered)
}

/// Derive the typed manifest from an already rendered [`Artifacts`] value.
///
/// # Errors
///
/// Returns a read/parse error for the base Tauri config.
pub fn ManifestFrom(
	Root: &std::path::Path,

	Rendered: &Artifacts,
) -> Result<SurfaceManifest, String> {
	let BaseConfig = ::ToolsCore::TauriConfig::ReadBase(Root)?;

	let CspDirectives = BaseConfig
		.pointer("/app/security/csp")
		.and_then(|Each| Each.as_object())
		.map(|Object| Object.keys().cloned().collect::<Vec<_>>())
		.unwrap_or_default();

	let MIMERelative = Rendered
		.Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	let MIMERows = Hosted::Scan::File::Text(&Root.join(&MIMERelative))
		.ok()
		.and_then(|Source| ParseMIMERows(&Source).ok())
		.map(|Rows| Rows.len())
		.unwrap_or(0);

	let GatedCommands = Rendered
		.Commands
		.iter()
		.filter(|Each| !Each.Cfg.is_empty())
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let Artifacts = Rendered
		.Files
		.iter()
		.filter(|(Path, _)| Path.as_str() != CERTIFICATE)
		.map(|(Path, Text)| {
			ManifestArtifact {
				Path: Path.clone(),

				SHA256: Hosted::Digest::Bytes::Fn(Text.as_bytes()),

				Bytes: Text.len(),
			}
		})
		.collect::<Vec<_>>();

	let (Surfaces, Indices) = DedupeProfileSurfaces(&Rendered.Profiles);

	let Profiles = Rendered
		.Profiles
		.iter()
		.zip(Indices.iter())
		.map(|(Projection, Index)| {
			ProfileManifestRow {
				Name: Projection.Profile.clone(),

				CapabilityIdentifier: Projection.CapabilityIdentifier.clone(),

				PermissionIdentifier: Projection.PermissionIdentifier.clone(),

				Surface: *Index,

				AllowedCommands: Projection.AllowedCommands.len(),

				Permissions: Projection.Permissions.len(),

				CspDirectives: Projection.Csp.len(),
			}
		})
		.collect::<Vec<_>>();

	Ok(SurfaceManifest {
		Schema: "land.tauri-surface.manifest/1".to_string(),

		Descriptor: DESCRIPTOR.to_string(),

		RegisteredCommands: Rendered.Commands.len(),

		UniqueWireNames: Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<BBTreeSet<_>>()
			.len(),

		GatedCommands,

		RequiredPermissions: Rendered.Required.keys().cloned().collect(),

		Capabilities: Rendered
			.Descriptor
			.Capabilities
			.keys()
			.cloned()
			.collect(),

		CspDirectives,

		ProfileCount: Rendered.Profiles.len(),

		ProfileSurfaces: Surfaces.len(),

		Profiles,

		MIMERows,

		Artifacts,
	})
}

/// Render the typed Tauri surface manifest as pretty JSON with a trailing
/// newline for in-memory inspection and tests; no file is written.
///
/// # Errors
///
/// Returns a source error from [`Manifest`] or a serialisation error.
pub fn ManifestJSON(Root: &std::path::Path) -> Result<String, String> {
	let Manifest = Manifest(Root)?;

	let mut Text = serde_json::to_string_pretty(&Manifest)
		.map_err(|Cause| format!("manifest serialisation: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

/// The declared direct input roots of the Tauri surface derivation, in order:
/// the descriptor, the Tauri config profiles, the MIME table, the Rest Tauri
/// config fact, the Mountain source tree and every descriptor command/webview
/// source.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
fn Input_Roots(Root: &std::path::Path) -> Result<Vec<String>, String> {
	let Descriptor = ReadDescriptor(Root)?;

	let MIMERelative = Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	let mut Roots: Vec<String> = vec![
		DESCRIPTOR.to_string(),
		TAURI_CONFIG_BASE.to_string(),
		TAURI_CONFIG_PROD.to_string(),
		TAURI_CONFIG_STORE.to_string(),
		DEFAULT_MIME_TABLE.to_string(),
		TAURI_CONFIG_FACT.to_string(),
		MOUNTAIN_SOURCE.to_string(),
		MIMERelative,
	];

	for ProfileInput in PROFILE_INPUT_ROOTS {
		Roots.push((*ProfileInput).to_string());
	}

	for Source in Descriptor
		.Command_Sources
		.iter()
		.chain(Descriptor.Webview_Sources.iter())
	{
		Roots.push(Source.clone());
	}

	Ok(Roots)
}

/// Every direct source file the Tauri surface derivation reads, as sorted
/// repository-relative forward-slashed paths.
///
/// The list is the one fingerprint source: the descriptor, the Tauri config
/// profiles, the MIME table, the Rest Tauri config fact, the Mountain source
/// tree and every descriptor command/webview source. Missing optional files
/// are skipped; directories are walked recursively in sorted order.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
pub fn Fingerprint_Files(
	Root: &std::path::Path,
) -> Result<Vec<String>, String> {
	let Roots: Vec<std::path::PathBuf> = Input_Roots(Root)?
		.into_iter()
		.filter(|Relative| Relative != TAURI_CONFIG_FACT)
		.map(|Relative| Root.join(Relative))
		.collect();

	// Bounded parallel directory walk (symlinks followed, exactly like the
	// previous recursive `is_dir`/`is_file` classification); the returned
	// list is sorted and de-duplicated below, so worker scheduling never
	// affects the file set or its order.
	let Walked = Hosted::Derivation::Incremental::Walk_Files(
		&Roots,
		true,
		Hosted::Derivation::Incremental::Workers(),
	);

	let mut Files: Vec<String> = Walked
		.into_iter()
		.filter_map(|At| Hosted::Path::Relative::Fn(Root, &At))
		.collect();

	Files.sort();

	Files.dedup();

	Ok(Files)
}

/// The declared direct input rows of the Tauri surface certificate: one
/// `File` row per declared input file and one `Directory` row per declared
/// input tree, digested by `Provenance::Digest::Directory`. Missing optional
/// inputs are skipped; duplicate declarations keep their first position.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
pub fn Input_Rows(
	Root: &std::path::Path,
) -> Result<Vec<Hosted::Certificate::DigestRow>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Rows: Vec<Hosted::Certificate::DigestRow> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Relative in Input_Roots(Root)? {
		if !Seen.insert(Relative.clone()) {
			continue;
		}

		if Relative == TAURI_CONFIG_FACT {
			if let Ok((SHA, Bytes)) = Tauri_Config_Section_Digest(Root) {
				Rows.push(Hosted::Certificate::DigestRow {
					Path: String::from(TAURI_CONFIG_FACT_SECTION),
					Kind: String::from("Section"),
					SHA256: SHA,
					Bytes,
					Policy: String::new(),
				});
			}

			continue;
		}

		let At = Root.join(&Relative);

		if At.is_file() {
			if let Ok(Row) =
				Hosted::Certificate::DigestRow::From_File(Root, &Relative)
			{
				Rows.push(Row);
			}
		} else if At.is_dir() {
			if let Ok((SHA, Bytes)) =
				::Generator::Provenance::Digest::Directory(&At)
			{
				Rows.push(Hosted::Certificate::DigestRow {
					Path: Relative,
					Kind: String::from("Directory"),
					SHA256: SHA,
					Bytes,
					Policy: String::new(),
				});
			}
		}
	}

	Ok(Rows)
}

/// Canonical digest and byte length of the typed `Upstream.TauriConfig` fact
/// rows, shared by the certificate input row and the derivation fingerprint so
/// unrelated store writes never stale the Tauri surface certificate.
pub fn Tauri_Config_Section_Digest(
	Root: &std::path::Path,
) -> Result<(String, u64), String> {
	let Store = Root.join(TAURI_CONFIG_FACT);

	let Fact = Store::Upstream::TauriConfig::Read(&Store)
		.map_err(|Why| format!("tauri config fact section: {Why}"))?;

	let Bytes = serde_json::to_vec(&Fact)
		.map_err(|Why| format!("tauri config fact section: {Why}"))?;

	Ok((Hosted::Digest::Bytes::Fn(&Bytes), Bytes.len() as u64))
}

/// Render the canonical `Land.Certificate/1` provenance for one rendered
/// surface: Deriver key, one input row per fingerprint source file, one
/// output row per rendered artefact and the typed surface facts in
/// `Metadata.Surface`.
fn Certificate_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		"Maintain Tools TauriSurface",

		<crate::Tools::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::VERSION,

		crate::Tools::Derive::TAURI_SURFACE_DOMAIN_ID,

		REGENERATE_COMMAND,
	)
}

/// Build the fresh engine certificate for one rendered surface.
fn Certificate_Engine(
	Root: &std::path::Path,

	Outputs: &[(String, String)],

	Manifest: &SurfaceManifest,
) -> Result<Hosted::Derivation::Certificate, String> {
	let Key = crate::Tools::Derive::TauriSurface_Key(Root)
		.map_err(|Why| format!("certificate key: {Why}"))?;

	let Inputs = Input_Rows(Root)?;

	let Outputs = Outputs
		.iter()
		.map(|(Path, Text)| {
			Hosted::Certificate::DigestRow::From_Text(Path, Text)
				.With_Policy("CheckedIn")
		})
		.collect::<Vec<_>>();

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(String::from("Land.TauriSurface/1")),
	);

	Metadata.insert(
		String::from("Surface"),
		serde_json::to_value(Manifest).unwrap_or(serde_json::Value::Null),
	);

	let Generator = Certificate_Generator();

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Hosted::Provenance::Emit::Attach(&Generator, &mut Certificate);

	Certificate.Inputs = Inputs;

	Certificate.Outputs = Outputs;

	Certificate.Metadata = Metadata;

	Ok(Certificate)
}

/// Render the canonical certificate text for one rendered surface.
fn RenderCertificate(
	Root: &std::path::Path,

	Outputs: &[(String, String)],

	Manifest: &SurfaceManifest,
) -> Result<String, String> {
	let Certificate = Certificate_Engine(Root, Outputs, Manifest)?;

	Hosted::Provenance::Emit::JSON(&Certificate)
}

#[cfg(test)]
#[path = "TauriSurface/Tests.rs"]
mod Tests;
