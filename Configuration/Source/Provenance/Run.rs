//! # Provenance::Run: write or check the provenance manifest through the shared Deriver
//!
//! ## Contract
//!
//! - `Fn(Root, Check) -> Result<Outcome, String>`: derive the provenance
//!   manifest through `Hosted::Derivation::Machine`:
//!   - `Check == false`: publishes the typed `Derived::ProvenanceLedger` rows
//!     to `Target/Knowledge.redb` only when they differ, and publishes the
//!     typed `Derived::GenerationRegistry` rows (`Registry::Projection`) so
//!     cross-Element consumers read the generation ledger from the store;
//!   - `Check == true`: `Machine::Derive::<Domain>` computes the fresh manifest
//!     without writing, then `Check::Fn_With` compares it with the stored rows
//!     and `Manifest::Read_With` reads the stored manifest, both from one
//!     verified `Store::Derived::Read::Snapshot`; it adds `ManifestStale` when
//!     the stored manifest differs from the fresh derivation.
//! - `Outcome` exposes the typed manifest, its rendered text, the shared
//!   Deriver's `Key`, `Input_Key` and `Certificate` so callers never parse a
//!   projection.
//!
//! ## Limits
//!
//! - Writes only the typed provenance rows; each generator owns its artifacts.

use std::path::{Path, PathBuf};

use Hosted::Derivation::Certificate;
use ::Generator::Provenance::Model::Manifest::Struct as Manifest;

use super::Check::Finding;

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
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Run_Inner(Root, Check));

	let Detail = match &Outcome {
		Ok(Result) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				match Result.Changed {
					true => Hosted::Stage::Why_Rebuilt::Output_Changed,

					false => Hosted::Stage::Why_Rebuilt::Current,
				},
			)
			.With_Input(Result.Input_Key.clone())
			.With_Output(Result.Key.clone())
			.With_Changed(Result.Changed);

			if Check {
				Detail = Detail.With_Changed(false);
			}

			Detail
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	::Generator::Stage::Record(
		match Check {
			true => "Maintain.Provenance.Check",

			false => "Maintain.Provenance",
		},
		"Element/Maintain/Configuration/Source/Provenance/Run.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Run_Inner(Root:&Path, Check:bool) -> Result<Outcome, String> {
	let Machine = Hosted::Derivation::Machine::New();

	let Input = super::Domain::Input { Root:Root.to_path_buf() };

	if Check {
		let Derived = Machine
			.Derive::<super::Domain::Domain>(&Input)
			.map_err(|Why| Why.to_string())?;

		let Manifest = Derived.Value.clone();

		let Text = super::Manifest::JSON(&Manifest)?;

		// Read the check findings and the stored manifest through one verified
		// Store::Derived read transaction.
		let Snapshot =
			::Generator::Provenance::Digest::Open_Derived_Snapshot(Root);

		let mut Findings = super::Check::Fn_With(Root, Snapshot.as_ref())?;

		if let Ok(Stored) = super::Manifest::Read_With(Root, Snapshot.as_ref())
		{
			if Stored != Manifest
				&& !Findings.iter().any(|Each| {
					Each.Kind == super::Check::Kind::MissingManifest
				}) {
				Findings.push(Finding {
					ID:String::from("Manifest"),
					Kind:super::Check::Kind::ManifestStale,
					Path:::Generator::Provenance::Contract::Manifest_Relative
						.to_string(),
					Detail:String::from(
						"stored manifest rows differ from a fresh derivation",
					),
					Regen:::Generator::Provenance::Contract::Regen_Command
						.to_string(),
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

		let Changed = super::Manifest::Write(Root, &Emitted.Value)?;

		// The generation registry projection is published alongside the
		// provenance manifest so a standalone `Maintain Provenance` refreshes
		// both derived kinds; the typed `Registry` tables stay the owner.
		crate::Registry::Projection::Publish(Root)?;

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
