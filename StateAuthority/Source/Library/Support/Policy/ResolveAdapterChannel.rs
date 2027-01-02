//! # StateAuthority::Support::Policy::ResolveAdapterChannel: resolve one generated adapter channel property through the policy rows

/// Resolve a generated `<Family>Adapter.<Key>Channel` property reference to
/// the policy channel row's token.
pub(crate) fn Fn(
	Reference: &str,

	AdapterChannels: &BBTreeMap<(String, String), String>,
) -> Option<String> {
	let (Adapter, Property) = Reference.split_once('.')?;

	let Family = Adapter.strip_prefix("Sky")?.strip_suffix("Adapter")?;

	let Key = Property.strip_suffix("Channel")?;

	if Family.is_empty() || Key.is_empty() {
		return None;
	}

	AdapterChannels.get(&(Family.to_string(), Key.to_string())).cloned()
}

use bbtree::unsync::BBTreeMap;
