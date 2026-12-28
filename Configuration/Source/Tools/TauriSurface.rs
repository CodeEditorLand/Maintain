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
//! - Also derives the additive per-profile projection from the canonical
//!   profile/feature inputs (the same `Template::Profiles::Resolve::All` +
//!   `Codegen::Output::Tier::CargoFeatures::Of` join `FeatureMatrix` uses):
//!   `Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs`
//!   (typed profile-indexed table with deduplicated surfaces),
//!   `Element/Mountain/Configuration/Generated/Tauri/Profiles/<profile>.json`
//!   (profile-exact capability documents inlined by the opt-in build override)
//!   and `Element/Mountain/permissions/profiles/<profile>.toml` (profile-exact
//!   app permission aggregates). The aggregate `default` artifacts keep their
//!   historical bytes; the profile projection uses `CommandsForFeatures` so
//!   gated handlers are granted only by profiles that enable their
//!   `#[cfg(feature = "...")]` gate.
//! - `Verb::Enum::Generate { Check }`: write-if-changed (through
//!   `Runtime::Project::Fn`); `--Check` fails when any artefact would change.
//! - `Verb::Enum::Verify`: read-only validation of freshness, ACL completeness,
//!   capability permission validity/minimality, loopback remote patterns, CSP
//!   shape and cross-profile agreement, and the MIME table.
//! - `Check(Root) -> Validate::Report::Report`: the same validation in the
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

/// The `Maintain Tools TauriSurface` operations.
pub mod Verb {
	/// Generate the artefacts, or validate the committed surface.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum Enum {
		/// Write changed artefacts; `--Check` fails when any would change.
		#[command(name = "Generate")]
		Generate {
			/// Report stale artefacts and exit 1 instead of writing.
			#[arg(long = "Check", alias = "check")]
			Check:bool,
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
			Out:Option<std::path::PathBuf>,
		},
	}
}

/// The Tauri security descriptor path.
pub const DESCRIPTOR:&str = "Element/Mountain/Configuration/TauriSecurity.json";

/// The generated app-level command permission file.
pub const PERMISSIONS:&str = "Element/Mountain/permissions/default.toml";

/// The generated capability directory.
pub const CAPABILITIES_DIR:&str = "Element/Mountain/capabilities";

/// Mountain's authored Rust source root.
pub const MOUNTAIN_SOURCE:&str = "Element/Mountain/Configuration/Source";

/// The vendored Tauri core permission references.
pub const CORE_PERMISSIONS:&str =
	"Dependency/Tauri/Dependency/Tauri/crates/tauri/permissions";

/// The vendored Tauri plugin roots.
pub const PLUGIN_PERMISSIONS:&str =
	"Dependency/Tauri/Dependency/PluginsWorkspace/plugins";

/// The tracked base Tauri config.
pub const TAURI_CONFIG_BASE:&str = crate::Tools::TauriConfig::BASE;

/// The release profile config, when present.
pub const TAURI_CONFIG_PROD:&str = crate::Tools::TauriConfig::PROD;

/// The Microsoft Store profile config, when present.
pub const TAURI_CONFIG_STORE:&str = crate::Tools::TauriConfig::STORE;

/// The generated typed Rust table.
pub const GENERATED_SECURITY:&str =
	"Element/Mountain/Configuration/Generated/Tauri/Security.rs";

/// The generated typed profile-indexed security table (deduplicated surfaces
/// keyed by every resolved Land profile).
pub const GENERATED_SECURITY_PROFILES:&str =
	"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs";

/// Per-profile capability documents. They live outside `capabilities/` so
/// Tauri never enables them implicitly; the opt-in build override inlines the
/// active profile's document into `app.security.capabilities`.
pub const PROFILE_CAPABILITIES_DIR:&str =
	"Element/Mountain/Configuration/Generated/Tauri/Profiles";

/// Per-profile app permission files, discovered by Tauri's recursive
/// `permissions/**/*` scan. They only define identifiers; nothing is granted
/// until a capability references the profile-scoped identifier.
pub const PROFILE_PERMISSIONS_DIR:&str =
	"Element/Mountain/permissions/profiles";

/// Capability identifier prefix of one profile-exact capability.
pub const PROFILE_CAPABILITY_PREFIX:&str = "land-profile-";

/// App permission identifier prefix of one profile-exact command aggregate.
pub const PROFILE_PERMISSION_PREFIX:&str = "allow-mountain-commands-";

/// Opt-in build-driver environment flag (`=1`) that makes the Tauri config
/// override inline the active profile's capability. Off by default.
pub const PROFILE_ACL_ENV:&str = "LAND_TAURI_PROFILE_ACL";

/// Profile/feature inputs read by the per-profile projection. They are the
/// same canonical inputs `FeatureMatrix::Derive` fingerprints for its profile
/// rows (the knowledge counts do not affect the Tauri surface).
const PROFILE_INPUT_ROOTS:&[&str] = &[
	".config/land/profiles.toml",
	".config/land/generated/pairings.toml",
	".config/land/generated/Profile_Descriptors.rs",
	".config/land/generated/profiles",
	"Element/Mountain/Cargo.toml",
	"Element/Maintain/Configuration/Source/Codegen/Output/Tier/CargoFeatures.rs",
	"Element/Maintain/Configuration/Source/Codegen/Output/Tier/Table/Capabilities.rs",
];

/// The generated surface manifest (typed facts + artefact digests). The one
/// provenance certificate shape is `Hosted::Derivation::Certificate`, emitted
/// by `Tools TauriSurface Certificate` / `Machine::Derive`.
pub const MANIFEST:&str =
	"Element/Mountain/Configuration/Generated/Tauri/Manifest.json";

/// The canonical `Land.Certificate/1` provenance certificate for this
/// generator (one `Hosted::Derivation::Certificate`: Deriver key, input and
/// output digest rows, typed surface facts in `Metadata`).
pub const CERTIFICATE:&str =
	"Element/Mountain/Configuration/Generated/Tauri/Certificate.json";

/// The default static MIME table source.
pub const DEFAULT_MIME_TABLE:&str =
	"Substrate/Hosted/Source/MIME/FromExtension.rs";

/// The Rest-reflected tauri config fact, when present.
pub const TAURI_CONFIG_FACT:&str =
	"Element/Rest/Generated/Fact/tauriConfig.json";

/// The one command that regenerates every artefact.
pub const REGENERATE_COMMAND:&str =
	"cargo run -q -p Maintain -- Tools TauriSurface Generate";

/// Core plugin names that carry the `core:` permission prefix.
const CORE_PLUGINS:&[&str] = &[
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
const SOURCE_EXTENSIONS:&[&str] =
	&["ts", "tsx", "cts", "js", "mjs", "cjs", "astro", "html", "vue", "svelte"];

/// Directories skipped while scanning authored webview sources.
const SKIP_DIRECTORIES:&[&str] = &[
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
const CSP_DIRECTIVES:&[&str] = &[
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
const LOOPBACK_HOSTS:&[&str] = &["localhost", "127.0.0.1", "[::1]"];

/// One capability policy row from `TauriSecurity.json`.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct CapabilityPolicy {
	/// The `$schema` value copied into the generated capability.
	#[serde(default, rename = "schema")]
	pub Schema:Option<String>,

	/// Window label patterns.
	#[serde(default, rename = "windows")]
	pub Windows:Vec<String>,

	/// Remote URL policy.
	#[serde(default, rename = "remote")]
	pub Remote:Option<RemotePolicy>,

	/// App-level permission identifiers granted in addition to derived ones.
	#[serde(default, rename = "appPermissions")]
	pub App_Permissions:Vec<String>,
}

/// The remote URL pattern list of one capability policy.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct RemotePolicy {
	/// Loopback URL patterns.
	#[serde(default, rename = "urls")]
	pub URLs:Vec<String>,
}

/// The parsed `TauriSecurity.json` descriptor.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Descriptor {
	/// Capability name -> policy.
	#[serde(default, rename = "capabilities")]
	pub Capabilities:std::collections::BTreeMap<String, CapabilityPolicy>,

	/// Files whose `generate_handler![...]` blocks register app commands.
	#[serde(default, rename = "commandSources")]
	pub Command_Sources:Vec<String>,

	/// Authored webview source roots scanned for plugin usage.
	#[serde(default, rename = "webviewSources")]
	pub Webview_Sources:Vec<String>,

	/// The static MIME table source path override.
	#[serde(default, rename = "mimeTable")]
	pub MIME_Table:Option<String>,
}

/// One generated capability document.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Capability {
	/// The schema reference, omitted when the descriptor omits it.
	#[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
	pub Schema:Option<String>,

	/// The capability identifier.
	#[serde(rename = "identifier")]
	pub Identifier:String,

	/// Window label patterns.
	#[serde(rename = "windows")]
	pub Windows:Vec<String>,

	/// Remote URL policy, omitted when the descriptor omits it.
	#[serde(rename = "remote", skip_serializing_if = "Option::is_none")]
	pub Remote:Option<RemotePolicy>,

	/// Sorted unique permission identifiers.
	#[serde(rename = "permissions")]
	pub Permissions:Vec<String>,
}

/// One entry of a `generate_handler![...]` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerEntry {
	/// The Rust function name (last path segment).
	pub Fn_Name:String,

	/// The full Rust path with whitespace removed.
	pub Path:String,

	/// Feature names of preceding `#[cfg(feature = "...")]` attributes.
	pub Cfg:Vec<String>,
}

/// One registered handler resolved to its Tauri wire name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredCommand {
	/// The Rust function name.
	pub Fn_Name:String,

	/// The Tauri wire name (`rename = "..."` wins).
	pub Wire:String,

	/// Feature gates on the registration entry.
	pub Cfg:Vec<String>,

	/// The full Rust path.
	pub Path:String,
}

/// One `#[tauri::command]` definition found in Mountain's sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDefinition {
	/// The Tauri wire name.
	pub Wire:String,

	/// The repo-relative posix path of the defining file.
	pub File:String,
}

/// The parsed aggregate permission file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedPermissions {
	/// Every `commands.allow` wire name.
	pub Allow:Vec<String>,

	/// Every declared permission identifier.
	pub Identifiers:Vec<String>,

	/// The `[default]` aggregate's `permissions` entries.
	pub AggregatePermissions:Vec<String>,
}

/// One vendored permission reference document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionReference {
	/// The permission namespace.
	pub Namespace:String,

	/// Every valid identifier in the namespace, including
	/// `<namespace>:default`.
	pub Identifiers:std::collections::BTreeSet<String>,

	/// Identifiers included by the namespace's `default` permission set.
	pub DefaultIncludes:Vec<String>,
}

/// The vendored core/plugin references plus Mountain's app permissions.
#[derive(Debug, Clone, Default)]
pub struct PermissionCatalog {
	/// Namespace -> reference.
	pub Namespaces:std::collections::BTreeMap<String, PermissionReference>,

	/// App-level permission identifiers (bare names).
	pub App:std::collections::BTreeSet<String>,
}

/// The result of classifying one permission identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedPermission {
	/// `core:<plugin>`, `<plugin>` or `None` for an app permission.
	pub Namespace:Option<String>,

	/// The local name after the namespace.
	pub Local:String,

	/// Whether the namespace is a core plugin (`core:<plugin>`).
	pub Core:bool,
}

/// One grant implied by a listed `default` aggregate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedundantGrant {
	/// The redundant permission.
	pub Permission:String,

	/// The aggregate that already implies it.
	pub Aggregate:String,
}

/// The outcome of validating one capability permission list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionValidation {
	/// Hard errors.
	pub Errors:Vec<String>,

	/// Grants already implied by a listed aggregate.
	pub Redundant:Vec<RedundantGrant>,
}

/// One static extension -> media-type row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MIMERow {
	/// Extension without the dot.
	pub Extension:String,

	/// Canonical media type.
	pub MediaType:String,
}

/// Every artefact the generator renders from the repository's current sources.
#[derive(Debug, Clone)]
pub struct Artifacts {
	/// Repo-relative path -> expected text, in generation order.
	pub Files:Vec<(String, String)>,

	/// Registered commands in registration order.
	pub Commands:Vec<RegisteredCommand>,

	/// Required webview permissions -> reasons.
	pub Required:
		std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,

	/// The parsed descriptor.
	pub Descriptor:Descriptor,

	/// Profile-exact security projections, one per resolved Land profile in
	/// profile-name order. Purely derived from the canonical profile features,
	/// the resolved handler registrations, the descriptor and the CSP.
	pub Profiles:Vec<ProfileProjection>,
}

/// One resolved Land profile's exact Tauri security projection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProfileProjection {
	/// Land profile name (for example `production` or `debug-reactor`).
	pub Profile:String,

	/// Cargo profile the route builds with (`dev` or `release`).
	pub CargoProfile:String,

	/// Resolved Mountain Cargo features (route features plus tier-derived
	/// features), sorted and deduplicated.
	pub Features:Vec<String>,

	/// Capability identifier of the profile-exact capability document.
	pub CapabilityIdentifier:String,

	/// App permission identifier of the profile-exact command aggregate.
	pub PermissionIdentifier:String,

	/// Sorted unique webview/plugin permissions plus the profile-scoped app
	/// permission aggregate.
	pub Permissions:Vec<String>,

	/// Sorted unique application command wire names this profile may invoke.
	pub AllowedCommands:Vec<String>,

	/// CSP directive/value pairs for the profile's Tauri config.
	pub Csp:Vec<(String, String)>,

	/// Rendered capability document (`Profiles/<profile>.json`).
	pub CapabilityJSON:String,

	/// Rendered app permission TOML (`permissions/profiles/<profile>.toml`).
	pub PermissionTOML:String,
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
	pub Permissions:Vec<String>,

	/// Sorted unique allowed application command wire names.
	pub AllowedCommands:Vec<String>,

	/// CSP directive/value pairs.
	pub Csp:Vec<(String, String)>,
}

/// One profile row recorded in the surface manifest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProfileManifestRow {
	/// Land profile name.
	pub Name:String,

	/// Profile-exact capability identifier.
	pub CapabilityIdentifier:String,

	/// Profile-exact app permission identifier.
	pub PermissionIdentifier:String,

	/// Index into the deduplicated surface table.
	pub Surface:usize,

	/// Number of allowed commands in the profile surface.
	pub AllowedCommands:usize,

	/// Number of granted permissions in the profile surface.
	pub Permissions:usize,

	/// Number of CSP directives in the profile surface.
	pub CspDirectives:usize,
}

/// The read-only validation result for the whole repository.
#[derive(Debug, Clone, Default)]
pub struct Validation {
	/// Hard errors.
	pub Errors:Vec<String>,

	/// Review notes.
	pub Warnings:Vec<String>,

	/// Registered handler count.
	pub RegisteredCommands:usize,

	/// Distinct wire names among registered handlers.
	pub RegisteredWireNames:usize,

	/// Sorted required webview permission identifiers.
	pub RequiredWebviewPermissions:Vec<String>,

	/// Static MIME row count.
	pub MIMERows:usize,

	/// Number of resolved profiles in the per-profile projection.
	pub ProfileCount:usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces:usize,

	/// Whether the generated transport manifest is present.
	pub TransportManifest:bool,

	/// The number of reflected tauriConfig fact rows, when cross-checked.
	pub TauriConfigFactRows:Option<usize>,
}

/// Validate the whole repository and return the shared-harness report.
///
/// Registered as `tauri-surface` by `Validate::Registry`.
pub fn Check(Root:&std::path::Path) -> crate::Validate::Report::Report {
	use crate::Validate::Report::Report;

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
pub fn Run(Root:&std::path::Path, Operation:Verb::Enum) -> Result<i32, String> {
	match Operation {
		Verb::Enum::Generate { Check } => Generate(Root, Check),

		Verb::Enum::Verify => Ok(Verify(Root)),

		Verb::Enum::Certificate { Out } => Certificate(Root, Out),
	}
}

/// Emit the shared Deriver certificate for the Tauri surface domain.
fn Certificate(
	Root:&std::path::Path,
	Out:Option<std::path::PathBuf>,
) -> Result<i32, String> {
	let Outcome = match crate::Tools::Derive::DeriveTauriSurface(Root) {
		Ok(Outcome) => Outcome,

		Err(Cause) => {
			eprintln!("error: {Cause:?}");

			return Ok(1);
		},
	};

	let mut Text = serde_json::to_string_pretty(&Outcome.Certificate)
		.map_err(|Cause| format!("certificate serialisation: {Cause}"))?;

	Text.push('\n');

	match Out {
		Some(Path) => {
			if let Some(Parent) = Path.parent() {
				if !Parent.as_os_str().is_empty() {
					std::fs::create_dir_all(Parent).map_err(|Cause| {
						format!("{}: {Cause}", Parent.display())
					})?;
				}
			}

			std::fs::write(&Path, Text)
				.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

			println!("wrote {}", Path.display());
		},

		None => print!("{Text}"),
	}

	Ok(0)
}

/// Render the artefacts, write changed ones (or report stale ones under
/// `Check`), and return the exit code.
fn Generate(Root:&std::path::Path, Check:bool) -> Result<i32, String> {
	let Rendered = RenderArtifacts(Root)?;

	let mut Changed = 0usize;

	for (RelativePath, Text) in &Rendered.Files {
		let AbsolutePath = Root.join(RelativePath);

		let Current = std::fs::read_to_string(&AbsolutePath).ok();

		if Current.as_deref() == Some(Text.as_str()) {
			println!("unchanged {RelativePath}");

			continue;
		}

		Changed += 1;

		if Check {
			eprintln!("stale {RelativePath}");

			continue;
		}

		crate::Runtime::Project::Fn(&AbsolutePath, Text)?;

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
fn Verify(Root:&std::path::Path) -> i32 {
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
pub fn RenderArtifacts(Root:&std::path::Path) -> Result<Artifacts, String> {
	let Text = std::fs::read_to_string(Root.join(DESCRIPTOR))
		.map_err(|Cause| format!("{DESCRIPTOR}: {Cause}"))?;

	let Descriptor:Descriptor = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{DESCRIPTOR}: invalid JSON ({Cause})"))?;

	let Commands =
		ResolveRegisteredCommands(Root, &Descriptor.Command_Sources)?;

	let Required =
		DeriveRequiredPermissions(Root, &Descriptor.Webview_Sources)?;

	let AllowedCommands = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let BaseConfig = crate::Tools::TauriConfig::ReadBase(Root)?;

	let Csp = BaseConfig
		.pointer("/app/security/csp")
		.cloned()
		.unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

	let mut Files:Vec<(String, String)> = Vec::new();

	Files.push((PERMISSIONS.to_string(), RenderPermissionsTOML(&Commands)));

	let mut Capabilities:std::collections::BTreeMap<String, Capability> =
		std::collections::BTreeMap::new();

	let RequiredPermissions =
		Required.keys().cloned().collect::<std::collections::BTreeSet<_>>();

	for (Name, Policy) in &Descriptor.Capabilities {
		let Capability = BuildCapability(Name, Policy, &RequiredPermissions);

		let JSON = RenderCapabilityJSON(&Capability)?;

		Files.push((format!("{CAPABILITIES_DIR}/{Name}.json"), JSON));

		Capabilities.insert(Name.clone(), Capability);
	}

	let Primary =
		Capabilities.get("default").or_else(|| Capabilities.values().next());

	let BaseCspPairs = CspPairs(&Csp);

	if let Some(Primary) = Primary {
		Files.push((
			GENERATED_SECURITY.to_string(),
			RenderTauriSecurityRust(Primary, &AllowedCommands, &BaseCspPairs),
		));
	}

	// Additive per-profile projection: the aggregate `default` artifacts above
	// keep their historical bytes; every resolved profile gets its own
	// least-privilege capability, permission aggregate and typed table row.
	let Configs = crate::Tools::TauriConfig::Configs::Read(Root);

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
			format!("{PROFILE_CAPABILITIES_DIR}/{}.json", Projection.Profile),
			Projection.CapabilityJSON.clone(),
		));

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

	let mut ManifestText = serde_json::to_string_pretty(&Manifest)
		.map_err(|Cause| format!("manifest serialisation: {Cause}"))?;

	ManifestText.push('\n');

	let mut Files = Base.Files.clone();

	Files.push((MANIFEST.to_string(), ManifestText));

	let CertificateText = RenderCertificate(Root, &Files, &Manifest)?;

	Files.push((CERTIFICATE.to_string(), CertificateText));

	Ok(Artifacts {
		Files,
		Commands:Base.Commands,
		Required:Base.Required,
		Descriptor:Base.Descriptor,
		Profiles:Base.Profiles,
	})
}

/// Read and parse one JSON file.
fn ReadJSON(Path:&std::path::Path) -> Result<serde_json::Value, String> {
	let Text = std::fs::read_to_string(Path)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: invalid JSON ({Cause})", Path.display()))
}

/// Render one capability as tab-indented JSON with a trailing newline.
fn RenderCapabilityJSON(Capability:&Capability) -> Result<String, String> {
	use serde::Serialize;

	let mut Buffer:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Serializer =
		serde_json::Serializer::with_formatter(&mut Buffer, Formatter);

	Capability
		.serialize(&mut Serializer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	let mut Text = String::from_utf8(Buffer)
		.map_err(|Cause| format!("capability serialisation: {Cause}"))?;

	Text.push('\n');

	Ok(Text)
}

/// Extract directive -> joined value pairs from a CSP object.
fn CspPairs(Csp:&serde_json::Value) -> Vec<(String, String)> {
	let mut Pairs = Vec::new();

	if let Some(Object) = Csp.as_object() {
		for (Directive, Raw) in Object {
			let Value = match Raw {
				serde_json::Value::String(Text) => Text.clone(),

				serde_json::Value::Array(Items) => {
					Items
						.iter()
						.map(|Each| {
							match Each {
								serde_json::Value::String(Text) => Text.clone(),

								Other => Other.to_string(),
							}
						})
						.collect::<Vec<_>>()
						.join(" ")
				},

				Other => Other.to_string(),
			};

			Pairs.push((Directive.clone(), Value));
		}
	}

	Pairs
}

/// Escape one string as a Rust string literal body.
fn RustString(Value:&str) -> String {
	format!(
		"\"{}\"",
		Value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
	)
}

/// Render the generated app-permission TOML from the registered commands.
pub fn RenderPermissionsTOML(Commands:&[RegisteredCommand]) -> String {
	let WireNames = Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<std::collections::BTreeSet<_>>()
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
pub fn ParsePermissionsTOML(Text:&str) -> Result<ParsedPermissions, String> {
	let Value:toml::Value =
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
fn CollectPermissionEntry(Entry:&toml::Value, Parsed:&mut ParsedPermissions) {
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
	Text:&str,

	Namespace:&str,
) -> PermissionReference {
	let mut Identifiers = std::collections::BTreeSet::new();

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

		let Identifier = match Raw.contains(':') {
			true => Raw.to_string(),

			false => format!("{Namespace}:{Raw}"),
		};

		DefaultIncludes.push(Identifier);
	}

	PermissionReference {
		Namespace:Namespace.to_string(),

		Identifiers,

		DefaultIncludes,
	}
}

/// Load the vendored core/plugin permission references plus Mountain's app
/// permissions.
pub fn LoadPermissionCatalog(Root:&std::path::Path) -> PermissionCatalog {
	let mut Catalog = PermissionCatalog::default();

	let CoreRoot = Root.join(CORE_PERMISSIONS);

	if let Ok(Entries) = std::fs::read_dir(&CoreRoot) {
		let mut Names = Entries
			.filter_map(|Each| Each.ok())
			.filter_map(|Each| Each.file_name().into_string().ok())
			.collect::<Vec<_>>();

		Names.sort();

		for Entry in Names {
			let Reference = CoreRoot
				.join(&Entry)
				.join("autogenerated")
				.join("reference.md");

			if let Ok(Text) = std::fs::read_to_string(&Reference) {
				let Namespace = format!("core:{Entry}");

				Catalog.Namespaces.insert(
					Namespace.clone(),
					ParsePermissionReference(&Text, &Namespace),
				);
			}
		}
	}

	let PluginRoot = Root.join(PLUGIN_PERMISSIONS);

	if let Ok(Entries) = std::fs::read_dir(&PluginRoot) {
		let mut Names = Entries
			.filter_map(|Each| Each.ok())
			.filter_map(|Each| Each.file_name().into_string().ok())
			.collect::<Vec<_>>();

		Names.sort();

		for Entry in Names {
			let Reference = PluginRoot
				.join(&Entry)
				.join("permissions")
				.join("autogenerated")
				.join("reference.md");

			if let Ok(Text) = std::fs::read_to_string(&Reference) {
				Catalog.Namespaces.insert(
					Entry.clone(),
					ParsePermissionReference(&Text, &Entry),
				);
			}
		}
	}

	let PermissionsRoot = Root.join("Element/Mountain/permissions");

	// Tauri discovers app permissions with the recursive `permissions/**/*`
	// pattern, so the catalog must include the per-profile files under
	// `permissions/profiles/` too (in deterministic path order).
	for Path in PermissionTOMLFiles(&PermissionsRoot) {
		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Ok(Parsed) = ParsePermissionsTOML(&Text) else {
			continue;
		};

		for Identifier in Parsed.Identifiers {
			Catalog.App.insert(Identifier);
		}

		if Text.lines().any(|Line| Line.trim() == "[default]") {
			Catalog.App.insert("default".to_string());
		}
	}

	Catalog
}

/// Every `.toml` file below `Directory`, sorted by path, matching Tauri's
/// recursive `permissions/**/*` app-permission discovery.
fn PermissionTOMLFiles(Directory:&std::path::Path) -> Vec<std::path::PathBuf> {
	fn Visit(At:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {
		let Ok(Entries) = std::fs::read_dir(At) else {
			return;
		};

		let mut Paths = Entries
			.filter_map(|Each| Each.ok())
			.map(|Each| Each.path())
			.collect::<Vec<_>>();

		Paths.sort();

		for Path in Paths {
			if Path.is_dir() {
				Visit(&Path, Out);
			} else if Path.is_file()
				&& Path.extension().and_then(|Each| Each.to_str())
					== Some("toml")
			{
				Out.push(Path);
			}
		}
	}

	let mut Out = Vec::new();

	Visit(Directory, &mut Out);

	Out
}

/// Split a permission identifier into its namespace and local name.
pub fn ClassifyPermission(Permission:&str) -> Option<ClassifiedPermission> {
	if Permission.starts_with("core:") {
		let Parts = Permission.split(':').collect::<Vec<_>>();

		if Parts.len() < 3 {
			return None;
		}

		return Some(ClassifiedPermission {
			Namespace:Some(format!("{}:{}", Parts[0], Parts[1])),

			Local:Parts[2..].join(":"),

			Core:true,
		});
	}

	if let Some((Namespace, Local)) = Permission.split_once(':') {
		return Some(ClassifiedPermission {
			Namespace:Some(Namespace.to_string()),

			Local:Local.to_string(),

			Core:false,
		});
	}

	Some(ClassifiedPermission {
		Namespace:None,

		Local:Permission.to_string(),

		Core:false,
	})
}

/// Validate one capability permission list against the catalog.
pub fn ValidateCapabilityPermissions(
	Permissions:&[String],

	Catalog:&PermissionCatalog,
) -> PermissionValidation {
	let mut Errors = Vec::new();

	let mut Redundant = Vec::new();

	let mut Seen = std::collections::BTreeSet::new();

	let mut Expanded:Vec<(String, std::collections::BTreeSet<String>)> =
		Vec::new();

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
							.collect::<std::collections::BTreeSet<_>>(),
					));
				}
			},
		}
	}

	for Permission in Permissions {
		for (Aggregate, Members) in &Expanded {
			if Permission != Aggregate && Members.contains(Permission) {
				Redundant.push(RedundantGrant {
					Permission:Permission.clone(),

					Aggregate:Aggregate.clone(),
				});
			}
		}
	}

	PermissionValidation { Errors, Redundant }
}

/// The permission identifier for one plugin command.
fn PermissionFor(Plugin:&str, Command:&str) -> String {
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
	Source:&str,

	File:&str,

	Add:&mut dyn FnMut(String, String),
) -> Result<(), String> {
	let APIImport =
		Hosted::Regex::Compile::Fn(r#"["']@tauri-apps/api/([a-z0-9-]+)["']"#)
			.expect("api import regex is valid");

	for Capture in APIImport.captures_iter(Source) {
		let Module = &Capture[1];

		match Module {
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

				let EmitTo =
					Hosted::Regex::Compile::Fn(r"\bemitTo\b|\bemit_to\b")
						.expect("emitTo regex is valid");

				if EmitTo.is_match(Source) {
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
		let Plugin = &Capture[1];

		let Command = &Capture[2];

		Add(PermissionFor(Plugin, Command), format!("{File}: {}", &Capture[0]));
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
	Root:&std::path::Path,

	WebviewSources:&[String],
) -> Result<
	std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
	String,
> {
	let mut Required:std::collections::BTreeMap<
		String,
		std::collections::BTreeSet<String>,
	> = std::collections::BTreeMap::new();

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
			let Source = std::fs::read_to_string(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Relative = RelativePosix(Root, &File);

			ScanWebviewSource(
				&Source,
				&Relative,
				&mut |Permission, Reason| {
					Required.entry(Permission).or_default().insert(Reason);
				},
			)?;
		}
	}

	Ok(Required)
}

/// Recursively list files under `Root` with one of `Extensions`, skipping
/// `Skip` directory names and `.test.`/`.spec.` files, in deterministic order.
fn WalkFiles(
	Root:&std::path::Path,

	Extensions:&[&str],

	Skip:&[&str],
) -> Result<Vec<std::path::PathBuf>, String> {
	let mut Found = Vec::new();

	WalkFilesVisit(Root, Extensions, Skip, &mut Found)?;

	Ok(Found)
}

/// Recursive worker for `WalkFiles`.
fn WalkFilesVisit(
	Directory:&std::path::Path,

	Extensions:&[&str],

	Skip:&[&str],

	Found:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	let mut Entries = std::fs::read_dir(Directory)
		.map_err(|Cause| format!("{}: {Cause}", Directory.display()))?
		.filter_map(|Each| Each.ok())
		.collect::<Vec<_>>();

	Entries.sort_by_key(|Each| Each.file_name());

	for Entry in Entries {
		let Full = Entry.path();

		let Metadata = std::fs::metadata(&Full)
			.map_err(|Cause| format!("{}: {Cause}", Full.display()))?;

		if Metadata.is_dir() {
			let Name = Entry.file_name().to_string_lossy().to_string();

			if Skip.contains(&Name.as_str()) {
				continue;
			}

			WalkFilesVisit(&Full, Extensions, Skip, Found)?;

			continue;
		}

		if !Metadata.is_file() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy().to_string();

		let Extension =
			Full.extension().and_then(|Each| Each.to_str()).unwrap_or("");

		if !Extensions.contains(&Extension) {
			continue;
		}

		if Name.contains(".test.") || Name.contains(".spec.") {
			continue;
		}

		Found.push(Full);
	}

	Ok(())
}

/// Render one capability document from the descriptor policy and required
/// webview permissions.
pub fn BuildCapability(
	Name:&str,

	Policy:&CapabilityPolicy,

	RequiredPermissions:&std::collections::BTreeSet<String>,
) -> Capability {
	let Permissions = RequiredPermissions
		.iter()
		.cloned()
		.chain(Policy.App_Permissions.iter().cloned())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	Capability {
		Schema:Policy.Schema.clone(),

		Identifier:Name.to_string(),

		Windows:Policy.Windows.clone(),

		Remote:Policy.Remote.clone(),

		Permissions,
	}
}

/// Render the typed Rust table compiled into Mountain from the same facts as
/// the generated TOML/JSON artefacts.
pub fn RenderTauriSecurityRust(
	Capability:&Capability,

	AllowedCommands:&[String],

	Csp:&[(String, String)],
) -> String {
	let mut Lines:Vec<String> = vec![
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
			RustString(&Capability.Identifier)
		),
		"".to_string(),
		"/// Webview plugin permissions granted by the generated capability."
			.to_string(),
		"#[allow(dead_code)]".to_string(),
		"pub const PERMISSIONS: &[&str] = &[".to_string(),
	];

	for Permission in &Capability.Permissions {
		Lines.push(format!("\t{},", RustString(Permission)));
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
		Lines.push(format!("\t{},", RustString(Name)));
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
			RustString(Directive),
			RustString(Value)
		));
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.join("\n")
}

/// Validate one CSP object (directive -> source list or trusted-types names).
pub fn ValidateCsp(
	Csp:&serde_json::Value,

	Label:&str,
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
pub fn ParseMIMERows(Source:&str) -> Result<Vec<MIMERow>, String> {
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
				Extension:Each[1].to_string(),

				MediaType:Each[2].to_string(),
			}
		})
		.collect())
}

/// Extract `("ext", "type")` rows from the `ROWS` expression.
fn ExtractMIMEExpr(Expr:&syn::Expr, Rows:&mut Vec<MIMERow>) -> bool {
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
					Extension:Extension.value(),

					MediaType:MediaType.value(),
				});
			}

			true
		},

		_ => false,
	}
}

/// Validate the static MIME table: unique, ASCII-sorted, canonical rows.
pub fn ValidateMIMERows(Rows:&[MIMERow]) -> Vec<String> {
	let mut Errors = Vec::new();

	let mut Seen = std::collections::BTreeSet::new();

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
fn IsLoopbackPattern(URL:&str) -> bool {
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
pub fn ValidateRepository(Root:&std::path::Path) -> Validation {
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
		.collect::<std::collections::BTreeSet<_>>()
		.len();

	Result.RequiredWebviewPermissions =
		Rendered.Required.keys().cloned().collect();

	Result.ProfileCount = Rendered.Profiles.len();

	Result.ProfileSurfaces = DedupeProfileSurfaces(&Rendered.Profiles).0.len();

	let Artifact = |Path:&str| -> Option<&String> {
		Rendered
			.Files
			.iter()
			.find(|(Relative, _)| Relative == Path)
			.map(|(_, Text)| Text)
	};

	// --- App permission file freshness + ACL completeness ---
	let PermissionsText = match std::fs::read_to_string(Root.join(PERMISSIONS))
	{
		Ok(Text) => Some(Text),

		Err(Cause) => {
			Result.Errors.push(format!("{PERMISSIONS}: {Cause}"));

			None
		},
	};

	if let Some(PermissionsText) = &PermissionsText {
		if Artifact(PERMISSIONS).map(|Each| Each.as_str())
			!= Some(PermissionsText.as_str())
		{
			Result.Errors.push(format!(
				"{PERMISSIONS}: stale; run `{REGENERATE_COMMAND}`"
			));
		}
	}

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
		let Allowed = Parsed
			.Allow
			.iter()
			.cloned()
			.collect::<std::collections::BTreeSet<_>>();

		let RegisteredWire = Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<std::collections::BTreeSet<_>>();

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

		let mut Counts:std::collections::BTreeMap<&str, usize> =
			std::collections::BTreeMap::new();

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

		if !AbsolutePath.exists() {
			Result.Errors.push(format!(
				"{RelativePath}: missing; run `{REGENERATE_COMMAND}`"
			));

			continue;
		}

		let ActualText = match std::fs::read_to_string(&AbsolutePath) {
			Ok(Text) => Text,

			Err(Cause) => {
				Result.Errors.push(format!("{RelativePath}: {Cause}"));

				continue;
			},
		};

		let Actual:serde_json::Value = match serde_json::from_str(&ActualText) {
			Ok(Value) => Value,

			Err(Cause) => {
				Result
					.Errors
					.push(format!("{RelativePath}: invalid JSON ({Cause})"));

				continue;
			},
		};

		let Generated:serde_json::Value = Artifact(&RelativePath)
			.and_then(|Text| serde_json::from_str(Text).ok())
			.unwrap_or(serde_json::Value::Null);

		if Actual != Generated {
			Result.Errors.push(format!(
				"{RelativePath}: stale; run `{REGENERATE_COMMAND}`"
			));
		}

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

		let WindowsOk = Actual
			.get("windows")
			.and_then(|Each| Each.as_array())
			.map(|Each| !Each.is_empty())
			.unwrap_or(false);

		if !WindowsOk {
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

		let AppPermissions = Policy
			.App_Permissions
			.iter()
			.cloned()
			.collect::<std::collections::BTreeSet<_>>();

		let Granted = Permissions
			.iter()
			.cloned()
			.collect::<std::collections::BTreeSet<_>>();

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
		.collect::<std::collections::BTreeSet<_>>();

	let RequiredSet = Rendered
		.Required
		.keys()
		.cloned()
		.collect::<std::collections::BTreeSet<_>>();

	let PrimaryPolicy = PrimaryPolicy(&Rendered.Descriptor);

	let AggregateGranted =
		BuildCapability("default", &PrimaryPolicy, &RequiredSet)
			.Permissions
			.into_iter()
			.collect::<std::collections::BTreeSet<_>>();

	let OtherAppPermissions = PrimaryPolicy
		.App_Permissions
		.iter()
		.filter(|Each| Each.as_str() != "default")
		.cloned()
		.collect::<std::collections::BTreeSet<_>>();

	let mut ProfileNames = std::collections::BTreeSet::new();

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

		let Enabled = Projection
			.Features
			.iter()
			.cloned()
			.collect::<std::collections::BTreeSet<_>>();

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

		let Granted = Projection
			.Permissions
			.iter()
			.cloned()
			.collect::<std::collections::BTreeSet<_>>();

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

				let Listed = Value
					.get("permissions")
					.and_then(|Each| Each.as_array())
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Each| Each.as_str().map(String::from))
							.collect::<Vec<_>>()
					})
					.unwrap_or_default();

				if Listed != Projection.Permissions {
					Result.Errors.push(format!(
						"{Label}: capability permissions differ from the projected permission list"
					));
				}

				let WindowsOk = Value
					.get("windows")
					.and_then(|Each| Each.as_array())
					.map(|Each| !Each.is_empty())
					.unwrap_or(false);

				if !WindowsOk {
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

	// --- Generated typed Rust table freshness ---
	for (RelativePath, Expected) in &Rendered.Files {
		if RelativePath == PERMISSIONS
			|| RelativePath.starts_with(&format!("{CAPABILITIES_DIR}/"))
		{
			continue;
		}

		let AbsolutePath = Root.join(RelativePath);

		if !AbsolutePath.exists() {
			Result.Errors.push(format!(
				"{RelativePath}: missing; run `{REGENERATE_COMMAND}`"
			));
		} else {
			let Actual =
				std::fs::read_to_string(&AbsolutePath).unwrap_or_default();

			if &Actual != Expected {
				Result.Errors.push(format!(
					"{RelativePath}: stale; run `{REGENERATE_COMMAND}`"
				));
			}
		}
	}

	// --- CSP across the Tauri config profiles ---
	let Configs = crate::Tools::TauriConfig::Configs::Read(Root);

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
			match ReadJSON(&FactPath) {
				Ok(Fact) => {
					if let Some(Rows) = Fact.as_array() {
						let mut ByKey:std::collections::BTreeMap<
							String,
							serde_json::Value,
						> = std::collections::BTreeMap::new();

						for Row in Rows {
							let Key = Row
								.get("Key")
								.and_then(|Each| Each.as_str())
								.unwrap_or("")
								.to_string();

							let Value = Row
								.get("Value")
								.cloned()
								.unwrap_or(serde_json::Value::Null);

							ByKey.insert(Key, Value);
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

						let HasDevCspRows = Rows.iter().any(|Row| {
							Row.get("Key")
								.and_then(|Each| Each.as_str())
								.map(|Key| {
									Key.starts_with("app.security.devCsp")
								})
								.unwrap_or(false)
						});

						if HasDevCspRows
							&& BaseConfig
								.pointer("/app/security/devCsp")
								.is_none()
						{
							Result.Warnings.push(format!(
								"{TAURI_CONFIG_FACT}: fact still carries app.security.devCsp rows after devCsp was removed from {TAURI_CONFIG_BASE}; refresh the Rest tauriConfig fact"
							));
						}

						Result.TauriConfigFactRows = Some(Rows.len());
					}
				},

				Err(Cause) => {
					Result.Warnings.push(format!(
						"{TAURI_CONFIG_FACT}: cannot cross-check CSP fact ({Cause})"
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

		let BothObjects = BaseCsp.is_some()
			&& !MissingCsp
			&& Csp.is_object()
			&& BaseCsp.as_ref().map(|Each| Each.is_object()).unwrap_or(false);

		if BothObjects && BaseCsp.as_ref() != Some(Csp) {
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

	match std::fs::read_to_string(Root.join(&MIMERelative)) {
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
fn JsDisplay(Value:&serde_json::Value) -> String {
	match Value {
		serde_json::Value::String(Text) => Text.clone(),

		serde_json::Value::Null => "null".to_string(),

		serde_json::Value::Bool(Flag) => Flag.to_string(),

		serde_json::Value::Number(Number) => Number.to_string(),

		Other => Other.to_string(),
	}
}

/// Render a repo-relative posix path for diagnostics.
pub fn RelativePosix(Root:&std::path::Path, Path:&std::path::Path) -> String {
	Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy().replace('\\', "/")
}

/// Parse the `generate_handler![...]` block into handler entries.
///
/// Uses the one shared syn parser (`Validate::Parse::Extract_Generate_Handler`)
/// for Rust that parses; the regex fallback below keeps the historical
/// behaviour when `syn::parse_file` refuses a source.
///
/// # Errors
///
/// Returns a message when the macro block is missing, unclosed or holds an
/// entry that is not a Rust function path.
pub fn ParseGenerateHandler(Source:&str) -> Result<Vec<HandlerEntry>, String> {
	if let Ok(Some(Shared)) =
		crate::Validate::Parse::Extract_Generate_Handler(Source)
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

				HandlerEntry { Path:Each.Name.clone(), Fn_Name:Each.Name, Cfg }
			})
			.collect());
	}

	ParseGenerateHandlerFallback(Source)
}

/// Whether `Name` is a plain ASCII Rust identifier.
fn IsIdentifier(Name:&str) -> bool {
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
	Source:&str,
) -> Result<Vec<HandlerEntry>, String> {
	let Marker = "generate_handler![";

	let Some(MarkerIndex) = Source.find(Marker) else {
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
	Root:&std::path::Path,

	SourceRoot:&std::path::Path,
) -> Result<std::collections::BTreeMap<String, Vec<CommandDefinition>>, String>
{
	let mut Index:std::collections::BTreeMap<String, Vec<CommandDefinition>> =
		std::collections::BTreeMap::new();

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
		let Text = match std::fs::read_to_string(&File) {
			Ok(Text) => Text,

			Err(_) => continue,
		};

		let Relative = RelativePosix(Root, &File);

		let mut Definitions:Vec<(String, String)> = Vec::new();

		if let Ok(Parsed) = syn::parse_file(&Text) {
			struct Collector {
				Definitions:Vec<(String, String)>,
			}

			impl<'ast> syn::visit::Visit<'ast> for Collector {
				fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
					for Attr in &Node.attrs {
						let IsCommand = IsCommandAttribute(Attr);

						if !IsCommand {
							continue;
						}

						let Fn_Name = Node.sig.ident.to_string();

						let mut Wire = Fn_Name.clone();

						if matches!(&Attr.meta, syn::Meta::List(_)) {
							let _ = Attr.parse_nested_meta(|Meta| {
								if Meta.path.is_ident("rename") {
									let Value = Meta.value()?;

									let Lit:syn::LitStr = Value.parse()?;

									Wire = Lit.value();
								}

								Ok(())
							});
						}

						self.Definitions.push((Fn_Name, Wire));
					}

					syn::visit::visit_item_fn(self, Node);
				}
			}

			let mut Collector = Collector { Definitions:Vec::new() };

			syn::visit::Visit::visit_file(&mut Collector, &Parsed);

			Definitions = Collector.Definitions;
		} else {
			for Capture in CommandRegex.captures_iter(&Text) {
				let Arguments =
					Capture.get(1).map(|Each| Each.as_str()).unwrap_or("");

				let Fn_Name = Capture[2].to_string();

				let Wire = RenameRegex
					.captures(Arguments)
					.map(|Each| Each[1].to_string())
					.unwrap_or_else(|| Fn_Name.clone());

				Definitions.push((Fn_Name, Wire));
			}
		}

		for (Fn_Name, Wire) in Definitions {
			Index.entry(Fn_Name).or_default().push(CommandDefinition {
				Wire,

				File:Relative.clone(),
			});
		}
	}

	Ok(Index)
}

/// Whether an attribute is `#[command]` or `#[tauri::command(...)]`.
fn IsCommandAttribute(Attr:&syn::Attribute) -> bool {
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
	Root:&std::path::Path,

	CommandSources:&[String],
) -> Result<Vec<RegisteredCommand>, String> {
	let Index = IndexTauriCommands(Root, &Root.join(MOUNTAIN_SOURCE))?;

	let mut Registered = Vec::new();

	for SourceRelative in CommandSources {
		let Source = std::fs::read_to_string(Root.join(SourceRelative))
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
				.collect::<std::collections::BTreeSet<_>>();

			if Wires.len() != 1 {
				return Err(format!(
					"{SourceRelative}: handler {} resolves to conflicting wire names: {}",
					Entry.Fn_Name,
					Wires.into_iter().collect::<Vec<_>>().join(", ")
				));
			}

			Registered.push(RegisteredCommand {
				Fn_Name:Entry.Fn_Name,

				Wire:Wires.into_iter().next().unwrap_or_default(),

				Cfg:Entry.Cfg,

				Path:Entry.Path,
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
	Commands:&[RegisteredCommand],

	EnabledFeatures:&std::collections::BTreeSet<String>,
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
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect()
}

/// Canonical resolved feature set of every Land profile, in profile-name
/// order: `(profile name, Cargo profile, sorted unique Mountain features)`.
///
/// Uses the same two canonical calls `FeatureMatrix::Derive::Fn` composes for
/// its profile rows: `Template::Profiles::Resolve::All` and
/// `Codegen::Output::Tier::CargoFeatures::Of`. The VS Code knowledge counts
/// are intentionally not joined here because they do not affect the Tauri
/// capability, permission or CSP projection.
///
/// # Errors
///
/// Returns a message naming the source when the workspace configuration,
/// route pairings or a profile environment cannot be resolved.
pub fn ResolvedProfileFeatures(
	Root:&std::path::Path,
) -> Result<Vec<(String, String, Vec<String>)>, String> {
	let Config =
		crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
			.map_err(|Each| format!("Land configuration: {Each}"))?;

	let Pairings = crate::Template::Profiles::Source::Fn(Root)
		.map_err(|Each| format!("route pairings: {Each}"))?;

	let Resolved =
		crate::Template::Profiles::Resolve::All(Root, &Config, &Pairings)
			.map_err(|Each| format!("route profiles: {Each}"))?;

	let mut Out:Vec<(String, String, Vec<String>)> =
		Vec::with_capacity(Resolved.len());

	for Profile in &Resolved {
		let Derived:Vec<&'static str> =
			crate::Codegen::Output::Tier::CargoFeatures::Of(|Key| {
				Profile.Environment.get(Key).map(String::as_str)
			});

		let mut Features = Profile.Features.clone();

		// Unified core: `FeatureCore` implies all five route capabilities, so
		// expand it before the `#[cfg(feature = "Route*")]` handler inclusion
		// decision (for example `MountainChannelFrame`, gated by `RouteIPC`).
		if Features.iter().any(|Each| {
			Each.as_str()

				== crate::Build::Resolution::Route::Output::Features::Core_Feature
		}) {
			for Gate in crate::Build::Resolution::Route::Output::Features::Core_Route_Gates
			{
				if !Features.iter().any(|Each| Each.as_str() == Gate) {
					Features.push(Gate.to_string());
				}
			}
		}

		for Feature in &Derived {
			if !Features.iter().any(|Each| Each == Feature) {
				Features.push((*Feature).to_string());
			}
		}

		Features.sort();

		Features.dedup();

		Out.push((
			Profile.Name.clone(),
			Profile.Cargo_Profile.clone(),
			Features,
		));
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}

/// Capability identifier of one profile-exact capability.
pub fn ProfileCapabilityIdentifier(Profile:&str) -> String {
	format!("{PROFILE_CAPABILITY_PREFIX}{Profile}")
}

/// App permission identifier of one profile-exact command aggregate.
pub fn ProfilePermissionIdentifier(Profile:&str) -> String {
	format!("{PROFILE_PERMISSION_PREFIX}{Profile}")
}

/// Render the app permission TOML for one profile's projected allow-list.
///
/// The file defines only `[[permission]]` (no `[default]` aggregate, which
/// remains owned by `permissions/default.toml`), so the grant is inert until
/// the profile capability references `allow-mountain-commands-<profile>`.
pub fn RenderProfilePermissionsTOML(
	Profile:&str,

	AllowedCommands:&[String],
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
	Profile:&str,

	Policy:&CapabilityPolicy,

	RequiredPermissions:&std::collections::BTreeSet<String>,
) -> Capability {
	let PermissionIdentifier = ProfilePermissionIdentifier(Profile);

	let mut Permissions = RequiredPermissions.clone();

	Permissions.insert(PermissionIdentifier);

	for App in &Policy.App_Permissions {
		if App == "default" {
			continue;
		}

		Permissions.insert(App.clone());
	}

	Capability {
		Schema:Policy.Schema.clone(),

		Identifier:ProfileCapabilityIdentifier(Profile),

		Windows:Policy.Windows.clone(),

		Remote:Policy.Remote.clone(),

		Permissions:Permissions.into_iter().collect(),
	}
}

/// Collapse profile projections onto deduplicated surfaces, in first-profile
/// order; returns the surface table and the surface index of every profile.
pub fn DedupeProfileSurfaces(
	Profiles:&[ProfileProjection],
) -> (Vec<ProfileSurface>, Vec<usize>) {
	let mut Surfaces:Vec<ProfileSurface> = Vec::new();

	let mut Indices:Vec<usize> = Vec::with_capacity(Profiles.len());

	for Projection in Profiles {
		let Surface = ProfileSurface {
			Permissions:Projection
				.Permissions
				.iter()
				.filter(|Each| **Each != Projection.PermissionIdentifier)
				.cloned()
				.collect(),

			AllowedCommands:Projection.AllowedCommands.clone(),

			Csp:Projection.Csp.clone(),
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
pub fn RenderSecurityProfilesRust(Profiles:&[ProfileProjection]) -> String {
	let (Surfaces, Indices) = DedupeProfileSurfaces(Profiles);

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

		"/// Deduplicated profile surfaces, in first-profile order.".to_string(),

		"pub const SURFACES: &[SecuritySurface] = &[".to_string(),
	];

	for Surface in &Surfaces {
		Lines.push("\tSecuritySurface {".to_string());

		Lines.push("\t\tPermissions: &[".to_string());

		for Permission in &Surface.Permissions {
			Lines.push(format!("\t\t\t{},", RustString(Permission)));
		}

		Lines.push("\t\t],".to_string());

		Lines.push("\t\tAllowedCommands: &[".to_string());

		for Command in &Surface.AllowedCommands {
			Lines.push(format!("\t\t\t{},", RustString(Command)));
		}

		Lines.push("\t\t],".to_string());

		Lines.push("\t\tCsp: &[".to_string());

		for (Directive, Value) in &Surface.Csp {
			Lines.push(format!(
				"\t\t\t({}, {}),",
				RustString(Directive),
				RustString(Value)
			));
		}

		Lines.push("\t\t],".to_string());

		Lines.push("\t},".to_string());
	}

	Lines.push("];".to_string());

	Lines.push("".to_string());

	Lines.push(
		"/// Every resolved Land profile, sorted by profile name.".to_string(),
	);

	Lines.push("pub const PROFILES: &[ProfileSecurity] = &[".to_string());

	for (Projection, Index) in Profiles.iter().zip(Indices.iter()) {
		Lines.push("\tProfileSecurity {".to_string());

		Lines
			.push(format!("\t\tProfile: {},", RustString(&Projection.Profile)));

		Lines.push(format!(
			"\t\tCapabilityIdentifier: {},",
			RustString(&Projection.CapabilityIdentifier)
		));

		Lines.push(format!(
			"\t\tPermissionIdentifier: {},",
			RustString(&Projection.PermissionIdentifier)
		));

		Lines.push(format!("\t\tSurface: {Index},"));

		Lines.push("\t},".to_string());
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
	Resolved:&[(String, String, Vec<String>)],

	Commands:&[RegisteredCommand],

	Required:&std::collections::BTreeMap<
		String,
		std::collections::BTreeSet<String>,
	>,

	Policy:&CapabilityPolicy,

	BaseCsp:&[(String, String)],

	ReleaseCsp:Option<&[(String, String)]>,
) -> Result<Vec<ProfileProjection>, String> {
	let RequiredSet =
		Required.keys().cloned().collect::<std::collections::BTreeSet<_>>();

	let mut Projections:Vec<ProfileProjection> =
		Vec::with_capacity(Resolved.len());

	for (Profile, CargoProfile, Features) in Resolved {
		let Enabled =
			Features.iter().cloned().collect::<std::collections::BTreeSet<_>>();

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
			Profile:Profile.clone(),
			CargoProfile:CargoProfile.clone(),
			Features:Features.clone(),
			CapabilityIdentifier:Capability.Identifier.clone(),
			PermissionIdentifier:ProfilePermissionIdentifier(Profile),
			Permissions:Capability.Permissions.clone(),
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
pub fn PrimaryPolicy(Descriptor:&Descriptor) -> CapabilityPolicy {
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
	Root:&std::path::Path,

	Profile:&str,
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
	pub Path:String,

	/// Lower-case hex SHA-256 of the rendered bytes.
	pub SHA256:String,

	/// Rendered byte length.
	pub Bytes:usize,
}

/// A typed, serialisable manifest of Mountain's derived Tauri surface.
///
/// Reusable by Mountain's build, the shared Deriver and gates: it records the
/// facts derived from the parsed handler registrations, capability descriptor,
/// authored webview sources, CSP and MIME table, plus the SHA-256 of every
/// artefact the generator would write. A build can compare its own derivation
/// with this manifest without reading generated projections. The one
/// provenance *certificate* shape is `Hosted::Derivation::Certificate`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SurfaceManifest {
	/// Manifest schema identifier.
	pub Schema:String,

	/// The descriptor path the facts were derived from.
	pub Descriptor:String,

	/// Number of registered handlers.
	pub RegisteredCommands:usize,

	/// Number of distinct wire names.
	pub UniqueWireNames:usize,

	/// Wire names of handlers gated by `#[cfg(feature = "...")]`.
	pub GatedCommands:Vec<String>,

	/// Sorted webview permission identifiers derived from authored sources.
	pub RequiredPermissions:Vec<String>,

	/// Capability identifiers emitted by the generator.
	pub Capabilities:Vec<String>,

	/// CSP directive names rendered into the typed Rust table.
	pub CspDirectives:Vec<String>,

	/// Number of resolved Land profiles in the per-profile projection.
	pub ProfileCount:usize,

	/// Number of distinct deduplicated profile security surfaces.
	pub ProfileSurfaces:usize,

	/// One row per resolved profile: identifiers, surface index and counts.
	pub Profiles:Vec<ProfileManifestRow>,

	/// Number of static MIME rows.
	pub MIMERows:usize,

	/// Every generated artefact with its digest and size.
	pub Artifacts:Vec<ManifestArtifact>,
}

/// Derive the typed Tauri surface manifest from the repository's sources.
///
/// # Errors
///
/// Returns the same source/parse errors as [`RenderArtifacts`].
pub fn Manifest(Root:&std::path::Path) -> Result<SurfaceManifest, String> {
	let Rendered = RenderArtifacts(Root)?;

	ManifestFrom(Root, &Rendered)
}

/// Derive the typed manifest from an already rendered [`Artifacts`] value.
///
/// # Errors
///
/// Returns a read/parse error for the base Tauri config.
pub fn ManifestFrom(
	Root:&std::path::Path,

	Rendered:&Artifacts,
) -> Result<SurfaceManifest, String> {
	let BaseConfig = crate::Tools::TauriConfig::ReadBase(Root)?;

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

	let MIMERows = std::fs::read_to_string(Root.join(&MIMERelative))
		.ok()
		.and_then(|Source| ParseMIMERows(&Source).ok())
		.map(|Rows| Rows.len())
		.unwrap_or(0);

	let GatedCommands = Rendered
		.Commands
		.iter()
		.filter(|Each| !Each.Cfg.is_empty())
		.map(|Each| Each.Wire.clone())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();

	let Artifacts = Rendered
		.Files
		.iter()
		.filter(|(Path, _)| {
			Path.as_str() != MANIFEST && Path.as_str() != CERTIFICATE
		})
		.map(|(Path, Text)| {
			ManifestArtifact {
				Path:Path.clone(),

				SHA256:Hosted::Digest::Bytes::Fn(Text.as_bytes()),

				Bytes:Text.len(),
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
				Name:Projection.Profile.clone(),

				CapabilityIdentifier:Projection.CapabilityIdentifier.clone(),

				PermissionIdentifier:Projection.PermissionIdentifier.clone(),

				Surface:*Index,

				AllowedCommands:Projection.AllowedCommands.len(),

				Permissions:Projection.Permissions.len(),

				CspDirectives:Projection.Csp.len(),
			}
		})
		.collect::<Vec<_>>();

	Ok(SurfaceManifest {
		Schema:"land.tauri-surface.manifest/1".to_string(),

		Descriptor:DESCRIPTOR.to_string(),

		RegisteredCommands:Rendered.Commands.len(),

		UniqueWireNames:Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<std::collections::BTreeSet<_>>()
			.len(),

		GatedCommands,

		RequiredPermissions:Rendered.Required.keys().cloned().collect(),

		Capabilities:Rendered.Descriptor.Capabilities.keys().cloned().collect(),

		CspDirectives,

		ProfileCount:Rendered.Profiles.len(),

		ProfileSurfaces:Surfaces.len(),

		Profiles,

		MIMERows,

		Artifacts,
	})
}

/// Render the typed Tauri surface manifest as pretty JSON with a trailing
/// newline.
///
/// # Errors
///
/// Returns a source error from [`Manifest`] or a serialisation error.
pub fn ManifestJSON(Root:&std::path::Path) -> Result<String, String> {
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
fn Input_Roots(Root:&std::path::Path) -> Result<Vec<String>, String> {
	let Text = std::fs::read_to_string(Root.join(DESCRIPTOR))
		.map_err(|Cause| format!("{DESCRIPTOR}: {Cause}"))?;

	let Descriptor:Descriptor = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{DESCRIPTOR}: invalid JSON ({Cause})"))?;

	let MIMERelative = Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	let mut Roots:Vec<String> = vec![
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
pub fn Fingerprint_Files(Root:&std::path::Path) -> Result<Vec<String>, String> {
	let Roots:Vec<std::path::PathBuf> = Input_Roots(Root)?
		.into_iter()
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

	let mut Files:Vec<String> = Walked
		.into_iter()
		.filter_map(|At| {
			At.strip_prefix(Root)
				.ok()
				.map(|Relative| Relative.to_string_lossy().replace('\\', "/"))
		})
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
	Root:&std::path::Path,
) -> Result<Vec<Hosted::Certificate::DigestRow>, String> {
	let mut Rows:Vec<Hosted::Certificate::DigestRow> = Vec::new();

	let mut Seen:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Relative in Input_Roots(Root)? {
		if !Seen.insert(Relative.clone()) {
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
			if let Ok((SHA, Bytes)) = crate::Provenance::Digest::Directory(&At)
			{
				Rows.push(Hosted::Certificate::DigestRow {
					Path:Relative,
					Kind:String::from("Directory"),
					SHA256:SHA,
					Bytes,
					Policy:String::new(),
				});
			}
		}
	}

	Ok(Rows)
}

/// Render the canonical `Land.Certificate/1` provenance for one rendered
/// surface: Deriver key, one input row per fingerprint source file, one
/// output row per rendered artefact and the typed surface facts in
/// `Metadata.Surface`.
fn RenderCertificate(
	Root:&std::path::Path,

	Outputs:&[(String, String)],

	Manifest:&SurfaceManifest,
) -> Result<String, String> {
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

	let mut Metadata = std::collections::BTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(String::from("Land.TauriSurface/1")),
	);

	Metadata.insert(
		String::from("Surface"),
		serde_json::to_value(Manifest).unwrap_or(serde_json::Value::Null),
	);

	let Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:crate::Tools::Derive::TAURI_SURFACE_DOMAIN_ID.to_string(),

		Generator:String::from("Maintain Tools TauriSurface"),

		Version:<crate::Tools::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::VERSION
			.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs,

		Outputs,

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:REGENERATE_COMMAND.to_string(),

		Policy:String::from("CheckedIn"),

		Metadata,
	};

	Hosted::Certificate::JSON(&Certificate)
}

#[cfg(test)]
#[path = "TauriSurface/Tests.rs"]
mod Tests;
