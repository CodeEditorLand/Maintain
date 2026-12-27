//! # Derive::FactKeys::ScmMethods: bare MainThread SCM protocol methods
//!
//! ## Contract
//!
//! - `Fn(Protocol:&serde_json::Value) -> Result<Vec<String>, String>`: every
//!   method name of the `MainThreadSCM` and `MainThreadQuickDiff` channels in
//!   `protocol.channels`, `$`-stripped, sorted and deduplicated.
//! - Refuses a protocol with no `protocol.channels` object and a missing
//!   channel instead of inventing or skipping a name.
//!
//! ## Limits
//!
//! - Reads only the channel method keys; method signatures are not inspected.

/// Bare MainThread SCM protocol methods from the parsed protocol fact.
///
/// # Errors
///
/// Returns an error naming the missing `protocol.channels` object or channel.
pub fn Fn(Protocol:&serde_json::Value) -> Result<Vec<String>, String> {
	let Some(Channels) = Protocol
		.get("protocol")
		.and_then(|Each| Each.get("channels"))
		.and_then(|Each| Each.as_object())
	else {
		return Err(String::from(
			"vscode-protocol.json has no `protocol.channels` object",
		));
	};

	let mut Seen = std::collections::BTreeSet::<String>::new();

	for Channel in super::Constants::ScmProtocolChannels {
		let Some(Entry) = Channels.get(Channel) else {
			return Err(format!(
				"protocol fact is missing channel `{Channel}`"
			));
		};

		if let Some(Methods) =
			Entry.get("methods").and_then(|Each| Each.as_object())
		{
			for Wire in Methods.keys() {
				let Name = Wire.strip_prefix('$').unwrap_or(Wire);

				if !Name.is_empty() {
					Seen.insert(Name.to_string());
				}
			}
		}
	}

	Ok(Seen.into_iter().collect())
}
