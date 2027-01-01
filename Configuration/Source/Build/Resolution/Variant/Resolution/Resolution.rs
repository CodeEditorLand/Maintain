//! # Build::Resolution::Variant::Resolution::Resolution: One resolved variant, ready for the build to consume.

/// One resolved variant, ready for the build to consume.
#[derive(Debug, Clone)]
pub struct ResolutionResolutionRow {
	/// The canonical shell name.
	pub Variant: String,

	/// The shell page relative to the Land root.
	pub Shell: String,

	/// The workbench entry relative to the Land root.
	pub Workbench: String,

	/// The selected flavor overlays, in application order.
	pub Flavor: Vec<String>,

	/// The resolved environment the build receives.
	pub Environment: BBTreeMap<String, String>,

	/// The resolved `Tier*` table, sorted by key.
	pub Tiers: BBTreeMap<String, String>,

	/// The stable digest of the resolved flavor.
	pub Digest: String,
}

use bbtree::unsync::BBTreeMap;

use self::ResolutionResolutionRow as Resolution;
