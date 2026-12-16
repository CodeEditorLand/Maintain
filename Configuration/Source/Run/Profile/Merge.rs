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

use FactoryMacro::T;

use crate::Run::Profile::Entry::Struct as Profile;

/// Merge two profiles, the second overriding the first.
pub fn Fn(Base:&Profile, Override:&Profile) -> Profile {
	Profile {
		Name:Base.Name.clone(),

		Description:Override
			.Description
			.clone()
			.or_else(|| Base.Description.clone()),

		Workbench:Override.Workbench.clone().or_else(|| Base.Workbench.clone()),

		Environment:{
			let mut Environment = T!(Base.Environment.clone() |> Default);

			match &Override.Environment {
				Some(OverrideEnvironment) => {
					for (Key, Value) in OverrideEnvironment {
						Environment.insert(Key.clone(), Value.clone());
					}
				},

				None => {},
			}

			match Environment.is_empty() {
				true => None,

				false => Some(Environment),
			}
		},

		RunConfig:Override.RunConfig.clone().or_else(|| Base.RunConfig.clone()),
	}
}
