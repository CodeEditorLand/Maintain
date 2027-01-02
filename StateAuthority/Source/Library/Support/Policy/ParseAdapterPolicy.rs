//! # StateAuthority::Support::Policy::ParseAdapterPolicy: parse the authored SkyBridgeAdapters policy into family names and channel rows

/// Parse the authored SkyBridgeAdapters policy into its family names and
/// channel rows (`(family, key) -> SkyEvent.<Name>` or channel string).
pub(crate) fn Fn(Source: &str) -> Result<AdapterPolicy, String> {
	let File: AdapterPolicyFile =
		serde_json::from_str(Source).map_err(|Cause| {
			format!(
				"state-authority: SkyBridgeAdapters policy invalid: {Cause}"
			)
		})?;

	let mut Out = AdapterPolicy::default();

	for (Family, Spec) in File.Families {
		Out.Families.insert(Family.clone());

		for Row in Spec.Channels {
			let Token = match Row.SkyEvent.as_deref() {
				Some(Event) if !Event.is_empty() => format!("SkyEvent.{Event}"),

				_ => {
					match Row.Channel.as_deref() {
						Some(Channel) if !Channel.is_empty() => {
							Channel.to_string()
						},

						_ => continue,
					}
				},
			};

			Out.Channels.insert((Family.clone(), Row.Key), Token);
		}
	}

	Ok(Out)
}

use crate::Support::Policy::AdapterPolicy::Struct::Struct as AdapterPolicy;
use crate::Support::Policy::AdapterPolicyFile::Struct::Struct as AdapterPolicyFile;
