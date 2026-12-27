//! # Provenance::Run: write or check the provenance manifest through the shared Deriver
//!
//! ## Contract
//!
//! - `Fn(Root, Check) -> Result<Outcome, String>`: derive the provenance
//!   manifest through `Hosted::Derivation::Machine`:
//!   - `Check == false`: `Machine::Emit::<Domain>` writes
//!     `Element/Maintain/Model/Provenance.json` only when its bytes differ;
//!   - `Check == true`: `Machine::Derive::<Domain>` computes the fresh manifest
//!     without writing, then `Check::Fn` compares it with disk and adds
//!     `ManifestStale` when the on-disk manifest bytes differ from the fresh
//!     derivation.
//! - `Outcome` exposes the typed manifest, its rendered text, the shared
//!   Deriver's `Key`, `Input_Key` and `Certificate` so callers never parse a
//!   projection.
//!
//! ## Limits
//!
//! - Writes only the provenance manifest; each generator owns its artifacts.

use std::path::{Path, PathBuf};

use Hosted::Derivation::Certificate;

use super::{Check::Finding, Model::Manifest::Struct as Manifest};

/// One provenance run result.
#[derive(Debug, Clone)]
pub struct Outcome {
	/// Land repository root.
	pub Root:PathBuf,

	/// Typed manifest value.
	pub Manifest:Manifest,

	/// Rendered manifest text.
	pub Text:String,

	/// Whether the write run changed the manifest on disk.
	pub Changed:bool,

	/// Findings from the check run; empty after a write run.
	pub Findings:Vec<Finding>,

	/// Final shared-Deriver key.
	pub Key:String,

	/// Base shared-Deriver input key.
	pub Input_Key:String,

	/// Shared-Deriver certificate for this run.
	pub Certificate:Certificate,

	/// Whether this was a check run.
	pub Check:bool,
}

fn Groups(Manifest:&Manifest) -> usize {
	Manifest.Generators.len() + Manifest.Artifacts.len()
}

/// Write or check the provenance manifest.
pub fn Fn(Root:&Path, Check:bool) -> Result<Outcome, String> {
	let Machine = Hosted::Derivation::Machine::New();

	let Input = super::Domain::Input { Root:Root.to_path_buf() };

	if Check {
		let Derived = Machine
			.Derive::<super::Domain::Domain>(&Input)
			.map_err(|Why| Why.to_string())?;

		let Manifest = Derived.Value.clone();

		let Text = super::Manifest::JSON(&Manifest)?;

		let mut Findings = super::Check::Fn(Root)?;

		let At = Root.join(super::Contract::Manifest_Relative);

		if let Ok(On_Disk) = std::fs::read_to_string(&At) {
			if On_Disk != Text
				&& !Findings.iter().any(|Each| Each.Kind == "MissingManifest")
			{
				Findings.push(Finding {
					ID:String::from("Manifest"),
					Kind:String::from("ManifestStale"),
					Path:super::Contract::Manifest_Relative.to_string(),
					Detail:String::from(
						"manifest bytes differ from a fresh derivation",
					),
					Regen:super::Contract::Regen_Command.to_string(),
				});
			}
		}

		Findings.sort_by(|A, B| {
			(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
		});

		Findings.dedup();

		Ok(Outcome {
			Root:Root.to_path_buf(),
			Manifest,
			Text,
			Changed:false,
			Findings,
			Key:Derived.Key.0.clone(),
			Input_Key:Derived.Input.0.clone(),
			Certificate:Derived.Certificate.clone(),
			Check:true,
		})
	} else {
		let Emitted = Machine
			.Emit::<super::Domain::Domain>(&Input)
			.map_err(|Why| Why.to_string())?;

		let Changed = Emitted.Emitted.iter().any(|Each| Each.Changed);

		let Text = super::Manifest::JSON(&Emitted.Value)?;

		Ok(Outcome {
			Root:Root.to_path_buf(),
			Manifest:Emitted.Value,
			Text,
			Changed,
			Findings:Vec::new(),
			Key:Emitted.Key.0.clone(),
			Input_Key:Emitted.Certificate.Input.0.clone(),
			Certificate:Emitted.Certificate,
			Check:false,
		})
	}
}

/// Number of generator/artifact groups in one outcome.
pub fn Group_Count(Outcome:&Outcome) -> usize { Groups(&Outcome.Manifest) }
