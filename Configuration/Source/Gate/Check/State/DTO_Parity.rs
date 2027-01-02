//! # Gate::Check::State::DTO::DTO_Parity: the DTO parity gate over Mountain DTO classification, Common DTO field parity and generated Sky/Mountain DTO outputs
//!
//! ## Contract
//!
//! - `Fn`: the DTO parity gate over Mountain DTO classification, Common DTO
//!   field parity and generated Sky/Mountain DTO outputs.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// The DTO parity gate: the Mountain DTO classification covers every serde
/// derive site under `Element/Mountain/Configuration/Source`, every `Mapped`
/// row resolves to a Common DTO with field parity (wire names for `Alias`,
/// Rust field names for `Adapt`), every `Pending` row names a missing shape
/// and an owner, every `Allow` row names a reason, and the generated Sky and
/// Mountain DTO outputs equal a fresh `CodegenDTO::Generator::DTO` render.
///
/// # Errors
///
/// Returns the first uncovered site, stale row, unresolved target, parity
/// mismatch, missing field or stale generated output.
pub fn Fn() -> Result<(), String> {
	const EXPECTED_SITES: usize = 111;

	const EXPECTED_MAPPED: usize = 21;

	const EXPECTED_PENDING: usize = 64;

	const EXPECTED_ALLOW: usize = 26;

	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Project = ::DeriveDTO::DTO::Derive::Surface::Fn::Fn(&LandRoot)?;

	let Manifest = &Project.Classification;

	if Manifest.Mapped.len() != EXPECTED_MAPPED
		|| Manifest.Pending.len() != EXPECTED_PENDING
		|| Manifest.Allow.len() != EXPECTED_ALLOW
	{
		return Err(format!(
			"DTO classification has Mapped {}/Pending {}/Allow {} rows, expected \
			 {EXPECTED_MAPPED}/{EXPECTED_PENDING}/{EXPECTED_ALLOW}",
			Manifest.Mapped.len(),
			Manifest.Pending.len(),
			Manifest.Allow.len()
		));
	}

	let mut Seen: BBTreeMap<(String, String), &'static str> = BBTreeMap::new();

	let Set = |Names: &[String]| -> BBTreeSet<String> {
		Names.iter().cloned().collect()
	};

	for Each in &Manifest.Mapped {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Common.is_empty()
			|| Each.Mode.is_empty()
		{
			return Err(format!(
				"DTO mapped row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!(
				"DTO mapped source `{}` is missing",
				Each.Path
			));
		}

		if Seen
			.insert((Each.Path.to_string(), Each.Struct.to_string()), "Mapped")
			.is_some()
		{
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}

		let Target = ::DeriveDTO::DTO::Derive::Surface::Common_Target::Fn(
			&Project,
			&Each.Common,
		)?;

		let Mountain = ::DeriveDTO::DTO::Derive::Surface::Mountain_Item::Fn(
			&LandRoot,
			&Each.Path,
			&Each.Struct,
		)?;

		if Target.Kind != Mountain.Kind {
			return Err(format!(
				"DTO mapped `{}::{}` is a {:?} but `{}` is a {:?}",
				Each.Path, Each.Struct, Mountain.Kind, Each.Common, Target.Kind
			));
		}

		let (Expected, Actual, Label) = match Each.Mode {
			"Alias" => match Target.Kind {
				::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Struct => {
					(
						Set(&::DeriveDTO::DTO::Wire::Fields::Wire_Fields::Fn(
							Target,
						)),
						Set(&Mountain.Wire_Fields),
						"wire field",
					)
				},

				::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Enum => {
					(
						Set(
							&::DeriveDTO::DTO::Wire::Fields::Wire_Variants::Fn(
								Target,
							),
						),
						Set(&Mountain.Wire_Variants),
						"wire variant",
					)
				},
			},

			"Adapt" => match Target.Kind {
				::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Struct => {
					(
						Set(&::DeriveDTO::DTO::Wire::Fields::Rust_Fields::Fn(
							Target,
						)),
						Set(&Mountain.Rust_Fields),
						"Rust field",
					)
				},

				::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Enum => {
					(
						Set(
							&::DeriveDTO::DTO::Wire::Fields::Rust_Variants::Fn(
								Target,
							),
						),
						Set(&Mountain.Rust_Variants),
						"Rust variant",
					)
				},
			},

			Other => {
				return Err(format!(
					"DTO mapped `{}::{}` has unknown Mode `{Other}`",
					Each.Path, Each.Struct
				));
			},
		};

		if Expected != Actual {
			return Err(format!(
				"DTO mapped `{}::{}` {Label} parity with `{}` differs: \
				 Common {:?} vs Mountain {:?}",
				Each.Path, Each.Struct, Each.Common, Expected, Actual
			));
		}
	}

	for Each in &Manifest.Pending {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Family.is_empty()
			|| Each.Missing.is_empty()
			|| Each.Owner.is_empty()
		{
			return Err(format!(
				"DTO pending row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!(
				"DTO pending source `{}` is missing",
				Each.Path
			));
		}

		if Seen
			.insert((Each.Path.to_string(), Each.Struct.to_string()), "Pending")
			.is_some()
		{
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}
	}

	for Each in &Manifest.Allow {
		if Each.Path.is_empty()
			|| Each.Struct.is_empty()
			|| Each.Reason.is_empty()
		{
			return Err(format!(
				"DTO allow row `{}::{}` has an empty field",
				Each.Path, Each.Struct
			));
		}

		if !LandRoot.join(&Each.Path).is_file() {
			return Err(format!("DTO allow source `{}` is missing", Each.Path));
		}

		if Seen
			.insert((Each.Path.to_string(), Each.Struct.to_string()), "Allow")
			.is_some()
		{
			return Err(format!(
				"duplicate DTO site: {}::{}",
				Each.Path, Each.Struct
			));
		}
	}

	let Sites =
		::DeriveDTO::DTO::Derive::Surface::Mountain_Sites::Fn(&LandRoot);

	if Sites.len() != EXPECTED_SITES {
		return Err(format!(
			"Mountain source has {} serde derive sites, expected \
			 {EXPECTED_SITES}",
			Sites.len()
		));
	}

	let mut Site_Set: BBTreeSet<(String, String)> = BBTreeSet::new();

	for Site in &Sites {
		if !Site_Set.insert(Site.clone()) {
			return Err(format!(
				"duplicate serde derive site: {}::{}",
				Site.0, Site.1
			));
		}
	}

	for Site in &Site_Set {
		if !Seen.contains_key(Site) {
			return Err(format!(
				"serde derive site missing from the DTO classification: {}::{}",
				Site.0, Site.1
			));
		}
	}

	for (Site, Bucket) in &Seen {
		if !Site_Set.contains(Site) {
			return Err(format!(
				"stale DTO classification entry ({Bucket}): {}::{}",
				Site.0, Site.1
			));
		}
	}

	if ::CodegenDTO::Generator::DTO::Fn::Fn(&LandRoot, true)
		.map_err(|Each| Each.to_string())?
	{
		return Err(String::from(
			"generated DTO outputs differ from CodegenDTO::Generator::DTO; run `Maintain \
			 Codegen DTO`",
		));
	}

	Ok(())
}

#[cfg(test)]
mod Test {
	#[test]
	fn dto_parity_classification_and_generated_outputs() {
		super::Fn().expect("DTO parity");
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
