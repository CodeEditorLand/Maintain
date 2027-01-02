//! # Derivation::ReactorDescriptors::Projection_Problems: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Projection_Problems` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Violations of the canonical routing projection wiring contract.
pub(super) fn Fn(
	Canonical_Source: &str,

	Projection_Source: &str,

	Dts_Source: &str,

	API_Source: &str,

	Effect_Source: &str,

	Reverse_Source: &str,
) -> Vec<String> {
	let mut Problems: Vec<String> = Vec::new();

	let Projection =
		Scan_Source("ReactorSchema/Projection.rs", Projection_Source);

	let Canonical = Scan_Source("ReactorSchema/Canonical.rs", Canonical_Source);

	let Dts = Scan_Source("ReactorSchema/VSCodeDts.rs", Dts_Source);

	let API = Scan_Source("ReactorSchema/VSCodeAPI.rs", API_Source);

	let Effect = Scan_Source("ReactorSchema/EffectClaim.rs", Effect_Source);

	let Reverse = Scan_Source("ReactorSchema/Reverse.rs", Reverse_Source);

	match &Projection {
		Ok(Scan) => {
			if !Scan
				.Functions
				.iter()
				.any(|Name| Name == "From_SurfaceDescriptor")
			{
				Problems.push(String::from(
					"Projection.rs: missing From_SurfaceDescriptor projection owner",
				));
			}

			if Scan.Descriptor_Literals == 0 {
				Problems.push(String::from(
					"Projection.rs: constructs no routing descriptors",
				));
			}

			if !Scan
				.Paths
				.iter()
				.any(|Path| Path_Last(Path) == "SurfaceDescriptor")
			{
				Problems.push(String::from(
					"Projection.rs: does not take a canonical Common::Notice::SurfaceDescriptor row"
				));
			}

			for Family in ["ExtensionAPI", "Effect", "ExternalProtocol"] {
				if !Scan.Paths.iter().any(|Path| Path_Last(Path) == Family) {
					Problems.push(format!(
						"Projection.rs: missing canonical {Family} projection arm"
					));
				}
			}
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Dts {
		Ok(Scan) => {
			Require_Projection(Scan, "VSCodeDts.rs", &mut Problems);

			Reject_Path(
				Scan,
				"VSCodeDts.rs",
				"Generated_Fact_VSCodeDts",
				&mut Problems,
			);
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Effect {
		Ok(Scan) => Require_Projection(Scan, "EffectClaim.rs", &mut Problems),

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Reverse {
		Ok(Scan) => Require_Projection(Scan, "Reverse.rs", &mut Problems),

		Err(Why) => Problems.push(Why.clone()),
	}

	match &API {
		Ok(Scan) => {
			if !Scan.Functions.iter().any(|Name| Name == "Enrich") {
				Problems.push(String::from(
					"VSCodeAPI.rs: missing Enrich signature enrichment owner",
				));
			}

			if !Scan.Calls.iter().any(|Call| Call == "get_mut") {
				Problems.push(String::from(
					"VSCodeAPI.rs: does not enrich an existing canonical projection entry",
				));
			}

			Reject_Path(
				Scan,
				"VSCodeAPI.rs",
				"Generated_Fact_VSCodeDts",
				&mut Problems,
			);
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	match &Canonical {
		Ok(Scan) => {
			let Ordered = [
				"VSCodeDts::Collect",
				"VSCodeAPI::Enrich",
				"EffectClaim::Collect",
				"Reverse::Collect",
			];

			let mut Previous: Option<usize> = None;

			for Required in Ordered {
				let Position = Scan.Calls.iter().position(|Call| {
					Call == Required || Call.ends_with(&format!("::{Required}"))
				});

				match Position {
					Some(Index) => {
						if let Some(Before) = Previous {
							if Index <= Before {
								Problems.push(format!(
									"Canonical.rs: {Required} is registered out of order"
								));
							}
						}

						Previous = Some(Index);
					},

					None => {
						Problems.push(format!(
							"Canonical.rs: missing {Required} registration"
						))
					},
				}
			}
		},

		Err(Why) => Problems.push(Why.clone()),
	}

	Problems
}


use super::Path_Last::Fn as Path_Last;
use super::Scan_Source::Fn as Scan_Source;
use super::Require_Projection::Fn as Require_Projection;
use super::Reject_Path::Fn as Reject_Path;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
