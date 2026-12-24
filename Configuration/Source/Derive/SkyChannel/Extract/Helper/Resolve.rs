//! # Derive::SkyChannel::Extract::Helper::Resolve: Add one emit row per helper reference whose module path suffix matches an emitting file.
//!
//! ## Contract
//!
//! - `Fn`: add one emit row per helper reference whose module path suffix
//!   matches an emitting file's module path.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Helper`; the parent module owns
//!   the shared contract.

use bbtree::unsync::BBTreeMap;

use crate::Derive::SkyChannel::Extract::Helper::Common_Suffix::Fn as Common_Suffix;
use crate::Derive::SkyChannel::Extract::Helper::Helper::Struct as Helper;
use crate::Derive::SkyChannel::Extract::Helper::Module_Key::Fn as Module_Key;
use crate::Derive::SkyChannel::Project::Emit;

/// Add one emit row per helper reference whose module path suffix matches an
/// emitting file's module path.
pub fn Fn(Emits:&[Emit::Struct], Helpers:&[Helper]) -> Vec<Emit::Struct> {
	let mut Files:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Emits {
		if let Some(Key) = Module_Key(&Each.File) {
			let Entry = Files.entry(Key).or_default();

			if !Entry.contains(&Each.Name) {
				Entry.push(Each.Name.clone());
			}
		}
	}

	let mut Resolved:Vec<Emit::Struct> = Emits.to_vec();

	for Each in Helpers {
		let mut Best = 0usize;

		let mut Matched:Vec<&String> = Vec::new();

		for Key in Files.keys() {
			let Common = Common_Suffix(Key, &Each.Path);

			if Common < 2 {
				continue;
			}

			if Common > Best {
				Best = Common;

				Matched.clear();

				Matched.push(Key);
			} else if Common == Best {
				Matched.push(Key);
			}
		}

		for Key in Matched {
			if let Some(Wires) = Files.get(Key) {
				for Wire in Wires {
					Resolved.push(Emit::Struct {
						File:Each.File.clone(),

						Name:Wire.clone(),
					});
				}
			}
		}
	}

	Resolved
}
