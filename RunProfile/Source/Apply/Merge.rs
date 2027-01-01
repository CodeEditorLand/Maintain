//! # RunProfile::Apply::Merge: the profile merge
//!
//! ## Contract
//!
//! - `Fn(Base:&Profile, Override:&Profile) -> Profile`: return a profile whose
//!   `Name` is `Base.Name`, whose `Description`, `Workbench` and `RunConfig`
//!   are `Override`'s when present else `Base`'s, and whose `Environment` is
//!   the key-by-key merge of both maps.
//! - `MUST` keep `Base.Name` regardless of `Override.Name` (mechanism: `Name:
//!   Base.Name.clone()`).
//! - `MUST` merge `Environment` key by key, `Override` winning on a shared key,
//!   and return `None` when the merged map is empty (mechanism: the insert loop
//!   and `match Environment.is_empty()`).
//! - Refuses a replaced environment map: the base map is cloned and each
//!   override key inserted (mechanism: the merge loop).
//!
//! ## Limits
//!
//! - Does not merge `RunConfig` field by field: an `Override.RunConfig`
//!   replaces the base one whole.
//! - Does not merge `Description` or `Workbench` beyond `Option` precedence.

/// Merge two profiles, the second overriding the first field by field and
/// environment key by key.
pub fn Fn(Base: &Profile, Override: &Profile) -> Profile {
	Profile {
		Description: Override
			.Description
			.clone()
			.or_else(|| Base.Description.clone()),

		Environment: {
			let mut Environment = M!(Base.Environment.clone() |> Default);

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

		Name: Base.Name.clone(),

		RunConfig: Override
			.RunConfig
			.clone()
			.or_else(|| Base.RunConfig.clone()),

		Workbench: Override
			.Workbench
			.clone()
			.or_else(|| Base.Workbench.clone()),
	}
}

use ::RunProfileModel::Entry::RunProfileModelEntryRow as Profile;
