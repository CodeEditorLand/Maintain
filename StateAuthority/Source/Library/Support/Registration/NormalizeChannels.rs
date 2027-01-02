//! # StateAuthority::Support::Registration::NormalizeChannels: normalize raw channel tokens through the generated SkyEvent table

/// Normalize raw channel tokens (`"sky://x"` or `SkyEvent.Name`) to channel
/// strings using Wind's generated SkyEvent table.
pub(crate) fn Fn(
	Raw: Vec<(String, String, String)>,

	EventByChannel: &BBTreeMap<String, String>,
) -> Vec<(String, String, String)> {
	Raw.into_iter()
		.map(|(Token, _, Handler)| {
			let Channel = if let Some(Name) = Token.strip_prefix("SkyEvent.") {
				EventByChannel
					.iter()
					.find(|(_, EventName)| EventName.as_str() == Name)
					.map(|(Channel, _)| Channel.clone())
					.unwrap_or_else(|| Token.clone())
			} else {
				Token.clone()
			};

			(Token, Channel, Handler)
		})
		.collect()
}

use bbtree::unsync::BBTreeMap;
