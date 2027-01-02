//! # FeatureCore::Render::Compact_Profile: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Compact_Profile` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// The compact `(Enabled, Inactive)` feature-index lists of one profile
/// snapshot. Generation-time round-trip: every enabled resolved row must equal
/// the row the generated `Features(Profile)` resolver reconstructs from
/// `FeatureDef`, so the compact representation cannot change runtime behavior.
pub(crate) fn Fn(
	Core: &Core,

	Snapshot: &FeatureSnapshot,

	Index_Of: &BBTreeMap<String, u8>,
) -> (Vec<u8>, Vec<u8>) {
	let mut Enabled: Vec<u8> = Vec::new();

	let mut Inactive: Vec<u8> = Vec::new();

	for Feature in Snapshot.Features.iter().filter(|Each| Each.Enabled) {
		let Key = format!("{}::{}", Feature.Owner, Feature.ID);

		let Index = match Index_Of.get(&Key) {
			Some(Index) => *Index,

			None => {
				panic!(
					"feature `{}` ({}) enabled in profile `{}` is not in the feature registry",
					Feature.ID, Feature.Owner, Snapshot.Profile
				)
			},
		};

		let Def = match Core.Features.get(Index as usize) {
			Some(Def) => Def,

			None => {
				panic!(
					"feature `{}` ({}) index {Index} is outside the feature registry",
					Feature.ID, Feature.Owner
				)
			},
		};

		let Inactive_Flag = Feature.Availability
			== Common::Domain::FeatureAvailability::Availability::Availability::Unavailable;

		let (Implementation, Availability) =
			Runtime_Fields(&Def.Owner, &Def.ID);

		let Expected_Availability = match Inactive_Flag {
			true => "Unavailable",

			false => Availability,
		};

		let Expected_Reason = match Inactive_Flag {
			true => {
				"enabled under FeatureCore; route branch inactive for this profile flavor"
			},

			false => "enabled",
		};

		if Feature.ID != Def.ID
			|| Feature.Owner != Def.Owner
			|| Feature.Strategy.Key() != Def.Strategy.Key()
			|| Feature.Availability.Key() != Expected_Availability
			|| Feature.Implementation != Implementation
			|| Feature.Reason != Expected_Reason
		{
			panic!(
				"profile `{}` feature `{}` ({}) does not round-trip through the compact FeatureDef row",
				Snapshot.Profile, Feature.ID, Feature.Owner
			);
		}

		Enabled.push(Index);

		if Inactive_Flag {
			Inactive.push(Index);
		}
	}

	(Enabled, Inactive)
}


use super::Runtime_Fields::Fn as Runtime_Fields;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
