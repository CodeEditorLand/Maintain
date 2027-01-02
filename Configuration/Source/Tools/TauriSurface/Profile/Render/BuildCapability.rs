//! # Tools::TauriSurface::Profile::Render::BuildCapability: render the profile-exact capability for one profile: the primary descriptor policy's windows/remote/schema, the required webview permissions and the profile-scoped command aggregate.
//!
//! ## Contract
//!
//! - `Fn`: Render the profile-exact capability for one profile: the primary descriptor policy's windows/remote/schema, the required webview permissions and the profile-scoped command aggregate.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render the profile-exact capability for one profile: the primary
/// descriptor policy's windows/remote/schema, the required webview
/// permissions and the profile-scoped command aggregate.
pub fn Fn(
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

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Descriptor::CapabilityPolicy::Struct as CapabilityPolicy;
use crate::Tools::TauriSurface::Profile::Identifier::Capability::Fn as ProfileCapabilityIdentifier;
use crate::Tools::TauriSurface::Profile::Identifier::Permission::Fn as ProfilePermissionIdentifier;
use crate::Tools::TauriSurface::Surface::Capability::Struct as Capability;
