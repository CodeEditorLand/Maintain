//! # Tools::TauriSurface::Surface::Render::All: render every generated artefact from the repository's current sources.
//!
//! ## Contract
//!
//! - `Fn`: Render every generated artefact from the repository's current
//!   sources.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render every generated artefact from the repository's current sources.
///
/// # Errors
///
/// Returns a message when a source cannot be read/parsed or a registered
/// handler cannot be resolved to exactly one command definition.
pub fn Fn(Root: &std::path::Path) -> Result<Artifacts, String> {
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Tools::TauriSurface::{
	Command::Resolve::Fn as ResolveRegisteredCommands,
	Constant::Artifact::{
		CapabilitiesDirectory::Const as CAPABILITIES_DIR,
		Certificate::Const as CERTIFICATE,
		GeneratedSecurity::Const as GENERATED_SECURITY,
		GeneratedSecurityProfiles::Const as GENERATED_SECURITY_PROFILES,
		Permissions::Const as PERMISSIONS,
		ProfilePermissionsDirectory::Const as PROFILE_PERMISSIONS_DIR,
	},
	Descriptor::{
		PrimaryPolicy::Fn as PrimaryPolicy,
		Read::Fn as ReadDescriptor,
	},
	Manifest::{
		Certificate::Render::Fn as RenderCertificate,
		From::Fn as ManifestFrom,
	},
	Profile::{
		Projection::Project::Fn as ProjectProfiles,
		Render::SecurityRust::Fn as RenderSecurityProfilesRust,
		Resolve::Features::Fn as ResolvedProfileFeatures,
	},
	Surface::{
		Artifacts::Struct as Artifacts,
		Build::Fn as BuildCapability,
		Capability::Struct as Capability,
		Csp::Pairs::Fn as CspPairs,
		Render::{
			CapabilityJSON::Fn as RenderCapabilityJSON,
			PermissionsTOML::Fn as RenderPermissionsTOML,
			SecurityRust::Fn as RenderTauriSecurityRust,
		},
	},
	Webview::Derive::Fn as DeriveRequiredPermissions,
};
