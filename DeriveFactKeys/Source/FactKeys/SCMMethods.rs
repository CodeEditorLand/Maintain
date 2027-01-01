//! # DeriveFactKeys::FactKeys::SCMMethods: bare MainThread SCM protocol methods
//!
//! ## Contract
//!
//! - `Fn(Protocol:&Store::Upstream::VSCodeProtocol::Fact) ->
//!   Result<Vec<String>, String>`: every method name of the `MainThreadSCM` and
//!   `MainThreadQuickDiff` typed protocol channels, `$`-stripped, sorted and
//!   deduplicated.
//! - Refuses a missing channel instead of inventing or skipping a name.
//!
//! ## Limits
//!
//! - Reads only the channel method keys; method signatures are not inspected.

/// Bare MainThread SCM protocol methods from the typed protocol fact.
///
/// # Errors
///
/// Returns an error naming the missing channel.
pub fn Fn(
	Protocol:&Store::Upstream::VSCodeProtocol::Fact,
) -> Result<Vec<String>, String> {

	let mut Seen = BBTreeSet::<String>::new();

	for Channel in super::Constants::SCMProtocolChannels {
		let Some(Entry) = Protocol.Channel(Channel) else {
			return Err(format!(
				"protocol fact is missing channel `{Channel}`"
			));
		};

		for Wire in &Entry.Methods {
			let Name = Wire.strip_prefix('$').unwrap_or(Wire);

			if !Name.is_empty() {
				Seen.insert(Name.to_string());
			}
		}
	}

	Ok(Seen.into_iter().collect())
}

use bbtree::unsync::BBTreeSet;
