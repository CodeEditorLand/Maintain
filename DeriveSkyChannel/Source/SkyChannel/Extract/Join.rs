//! # DeriveSkyChannel::SkyChannel::Extract::Join: Fold the emitter and listener rows into one row per channel.
//!
//! ## Contract
//!
//! - `Fn`: fold the emitter and listener rows into one row per channel.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract`; the parent module
//!   owns the shared contract.

/// Fold the emitter and listener rows into one row per channel.
pub fn Fn(
	Emits: &[Emit::ProjectEmit],

	Listens: &[Listen::ProjectListen],
) -> Vec<Channel::ProjectChannelRow> {
	let mut Found: BBTreeMap<String, Channel::ProjectChannelRow> =
		BBTreeMap::new();

	for Each in Emits {
		let Row = Found.entry(Each.Name.clone()).or_insert_with(|| {
			Channel::ProjectChannelRow {
				EmittedFrom: Vec::new(),

				ListenedFromSky: false,

				Name: Each.Name.clone(),

				DomMirror: String::new(),
			}
		});

		if !Row.EmittedFrom.contains(&Each.File) {
			Row.EmittedFrom.push(Each.File.clone());
		}
	}

	for Each in Listens {
		Found
			.entry(Each.Name.clone())
			.or_insert_with(|| {
				Channel::ProjectChannelRow {
					EmittedFrom: Vec::new(),

					ListenedFromSky: false,

					Name: Each.Name.clone(),

					DomMirror: String::new(),
				}
			})
			.ListenedFromSky = true;
	}

	Found.into_values().collect()
}

use bbtree::unsync::BBTreeMap;

use crate::SkyChannel::Project::{Channel, Emit, Listen};
