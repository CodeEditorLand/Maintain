
//! # Run::Profile::Merge: the profile merge
//!
//! ## What this is
//!
//! The one merge of two profiles: the second overrides the first field by
//! field, and an environment map is merged key by key.
//!
//! ## What it refuses
//!
//! - A replaced map: the two environments merge rather than replace.
//! - A renamed base: the merged profile keeps the base name.

use crate::Run::Profile::Entry::Struct as Profile;

/// Merge two profiles, the second overriding the first.
pub fn Fn(Base:&Profile, Override:&Profile) -> Profile {
	Profile {
		Name:Base.Name.clone(),

		Description:Override
			.Description
			.clone()
			.or_else(|| Base.Description.clone()),

		Workbench:Override
			.Workbench
			.clone()
			.or_else(|| Base.Workbench.clone()),

		Env: {
			let mut Env = Base.Env.clone().unwrap_or_default();

			match &Override.Env {
				Some(OverrideEnv) => {
					for (Key, Value) in OverrideEnv {
						Env.insert(Key.clone(), Value.clone());
					}
				}

				None => {}
			}

			match Env.is_empty() {
				true => None,

				false => Some(Env),
			}
		},

		RunConfig:Override
			.RunConfig
			.clone()
			.or_else(|| Base.RunConfig.clone()),
	}
}
