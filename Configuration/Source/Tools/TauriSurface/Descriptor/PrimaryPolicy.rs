//! # Tools::TauriSurface::Descriptor::PrimaryPolicy: the primary capability policy every profile capability inherits windows/remote/schema from: `default` when present, otherwise the first descriptor capability in key order.
//!
//! ## Contract
//!
//! - `Fn`: The primary capability policy every profile capability inherits windows/remote/schema from: `default` when present, otherwise the first descriptor capability in key order.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// The primary capability policy every profile capability inherits
/// windows/remote/schema from: `default` when present, otherwise the first
/// descriptor capability in key order.
pub fn Fn(Descriptor: &Descriptor) -> CapabilityPolicy {
	Descriptor
		.Capabilities
		.get("default")
		.or_else(|| Descriptor.Capabilities.values().next())
		.cloned()
		.unwrap_or_default()
}

use crate::Tools::TauriSurface::Descriptor::CapabilityPolicy::Struct as CapabilityPolicy;
use crate::Tools::TauriSurface::Descriptor::Descriptor::Struct as Descriptor;
