//! # Tools::TauriSurface::Profile::Projection::Project: derive every profile projection from already-resolved surface inputs.
//!
//! ## Contract
//!
//! - `Fn`: Derive every profile projection from already-resolved surface
//!   inputs.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Derive every profile projection from already-resolved surface inputs.
///
/// Pure and deterministic: profile order comes from
/// `Profile::Resolve::Features::Fn`, commands from `Command::Features::Fn`, CSP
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Tools::TauriSurface::{
	Command::{
		Features::Fn as CommandsForFeatures,
		Row::RegisteredCommand::Struct as RegisteredCommand,
	},
	Descriptor::CapabilityPolicy::Struct as CapabilityPolicy,
	Profile::{
		Identifier::Permission::Fn as ProfilePermissionIdentifier,
		Render::{
			BuildCapability::Fn as BuildProfileCapability,
			PermissionTOML::Fn as RenderProfilePermissionsTOML,
		},
		Row::ProfileProjection::Struct as ProfileProjection,
	},
	Surface::Render::CapabilityJSON::Fn as RenderCapabilityJSON,
};
