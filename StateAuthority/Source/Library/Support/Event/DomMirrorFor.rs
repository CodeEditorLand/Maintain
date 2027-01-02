//! # StateAuthority::Support::Event::DomMirrorFor: resolve one channel token to its cel DOM mirror

/// Resolve one channel token to its `cel:*` DOM mirror, if any.
pub(crate) fn Fn(
	Channel: &str,

	EventByChannel: &BBTreeMap<String, String>,

	Mirrors: &[(String, String)],
) -> Option<String> {
	let Name = Channel
		.strip_prefix("SkyEvent.")
		.map(str::to_string)
		.or_else(|| EventByChannel.get(Channel).cloned())?;

	Mirrors.iter().find(|(Key, _)| Key == &Name).map(|(_, Value)| Value.clone())
}

use bbtree::unsync::BBTreeMap;
