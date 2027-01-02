//! # Tools::TauriSurface::Profile::Projection::Project: derive every profile projection from already-resolved surface inputs.
//!
//! ## Contract
//!
//! - `Fn`: Derive every profile projection from already-resolved surface inputs.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Derive every profile projection from already-resolved surface inputs.
///
/// Pure and deterministic: profile order comes from
/// [`ResolvedProfileFeatures`], commands from [`CommandsForFeatures`], CSP
/// from the caller-selected profile config pairs.
pub fn Fn(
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

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Features::Fn as CommandsForFeatures;
use crate::Tools::TauriSurface::Command::Row::RegisteredCommand::Struct as RegisteredCommand;
use crate::Tools::TauriSurface::Descriptor::CapabilityPolicy::Struct as CapabilityPolicy;
use crate::Tools::TauriSurface::Profile::Identifier::Permission::Fn as ProfilePermissionIdentifier;
use crate::Tools::TauriSurface::Profile::Render::BuildCapability::Fn as BuildProfileCapability;
use crate::Tools::TauriSurface::Profile::Render::PermissionTOML::Fn as RenderProfilePermissionsTOML;
use crate::Tools::TauriSurface::Profile::Row::ProfileProjection::Struct as ProfileProjection;
use crate::Tools::TauriSurface::Surface::Render::CapabilityJSON::Fn as RenderCapabilityJSON;
