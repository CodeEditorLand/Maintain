//! # Tools::TauriSurface::Surface::Build: render one capability document from the descriptor policy and required webview permissions.
//!
//! ## Contract
//!
//! - `Fn`: Render one capability document from the descriptor policy and required webview permissions.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Render one capability document from the descriptor policy and required
/// webview permissions.
pub fn Fn(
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

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Descriptor::CapabilityPolicy::Struct as CapabilityPolicy;
use crate::Tools::TauriSurface::Surface::Capability::Struct as Capability;
