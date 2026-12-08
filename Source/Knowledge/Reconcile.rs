//! # Knowledge::Reconcile: a Plan against the Export that claims it
//!
//! ## What this is
//!
//! Reads the Plan's operation records and the Export's receipts, and states the
//! differences that matter: an operation with no satisfying receipt, a receipt
//! for an operation the Plan no longer carries, a receipt from another
//! projection, and a receipt whose artifact bytes no longer match the attempt
//! digest it recorded.
//!
//! ## Why it exists
//!
//! The generator writes both, but a build is a separate producer and a
//! regeneration is a separate run. Without this comparison, "the Export exists"
//! and "the Export describes this Plan" are indistinguishable - which is how a
//! stale receipt gets cited as evidence.
//!
//! A receipt also carries the digest of the bytes its attempt produced. Joining
//! on the operation name alone would let a receipt keep qualifying an operation
//! after the artifact was rewritten by another run, so the digest is checked
//! against the artifact the receipt names.
//!
//! ## What it refuses
//!
//! - A missing file: either database absent is a refusal, not an empty result.
//! - A scope mix-up: the Plan is opened as a Plan and the Export as an Export.
//! - A guessed operation: the join is the `Identity` and `Operation` fields,
//!   read from the records themselves.
//! - A foreign projection: a receipt naming a different projection never
//!   satisfies this Plan, even when its operation name matches.
//! - A drifted artifact: a receipt whose artifact bytes no longer hash to the
//!   recorded attempt is reported, not accepted.
//! - An unreadable artifact: reported as unverified rather than assumed correct
//!   or assumed stale.

use std::{collections::HashSet, path::Path};

use super::{Reader, Record, Scope, Table};
use crate::{
	Identity::Digest,
	Runtime::Error::{Enum, Result::Type},
};

/// Whether a receipt's artifact still matches its recorded attempt.
enum Verdict {
	/// The bytes hash to the recorded attempt.
	Match,

	/// The bytes are readable and hash to something else.
	Drift,

	/// The artifact could not be read.
	Unreadable,
}

/// Compare the Plan and the Export under the Land root.
pub fn Fn(LandRoot:&Path) -> Type<Record::Reconciliation::Type> {
	let PlanPath = LandRoot.join("Target/Knowledge/Plan/IPC.redb");

	let ExportPath = LandRoot.join("Target/Knowledge/Export/IPC.redb");

	for Each in [&PlanPath, &ExportPath] {
		match Each.exists() {
			true => {},

			false => {
				return Err(Enum::Refused(format!(
					"{}: missing; generate the Plan and the Export first",
					Each.display()
				)));
			},
		}
	}

	// The projection a receipt must name is the Plan's own identity: the
	// generator writes `IPC.redb` for the `IPC` projection, and a receipt
	// from any other projection is not evidence about this Plan.
	let Projection = PlanPath
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_string();

	let Plan = Reader::Fn(&PlanPath, Scope::Enum::Plan)?;

	let Export = Reader::Fn(&ExportPath, Scope::Enum::Export)?;

	let Operation = Plan.Each(Table::Operation)?;

	let Receipt = Export.Each(Table::Receipt)?;

	let mut Identities:Vec<String> = Vec::new();

	for (_, Bytes) in &Operation {
		Identities.push(Field(Bytes, "Identity")?);
	}

	// A receipt satisfies an operation only when it names this projection and
	// its artifact still hashes to the recorded attempt; the join is over sets,
	// so the comparison stays linear as both sides grow.
	let mut Satisfied:HashSet<String> = HashSet::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Failed:Vec<String> = Vec::new();

	let mut Foreign:Vec<String> = Vec::new();

	let mut Drifted:Vec<String> = Vec::new();

	let mut Unverified:Vec<String> = Vec::new();

	for (_, Bytes) in &Receipt {
		let Name = Field(Bytes, "Operation")?;

		let Status = Field(Bytes, "Status")?;

		Names.push(Name.clone());

		match Field(Bytes, "Projection")? == Projection {
			true => {},

			false => {
				Foreign.push(Name);

				continue;
			},
		}

		match Status.as_str() {
			"Generated" | "Unchanged" => {
				match Verify(LandRoot, Bytes)? {
					Verdict::Match => {
						Satisfied.insert(Name);
					},

					Verdict::Drift => {
						Drifted.push(Name);
					},

					Verdict::Unreadable => {
						Unverified.push(Name);
					},
				}
			},

			_ => {
				Failed.push(Name);
			},
		}
	}

	let Carried:HashSet<&String> = Identities.iter().collect();

	let Missing:Vec<String> = Identities
		.iter()
		.filter(|Each| !Satisfied.contains(*Each))
		.cloned()
		.collect();

	let Stale:Vec<String> =
		Names.iter().filter(|Each| !Carried.contains(*Each)).cloned().collect();

	// A failed attempt whose operation later succeeded is history, not a
	// defect: the operation has a selected successful receipt.
	let (Superseded, Failed):(Vec<String>, Vec<String>) = Failed
		.into_iter()
		.filter(|Each| Carried.contains(Each))
		.partition(|Each| Satisfied.contains(Each));

	Ok(Record::Reconciliation::Type {
		Plan:PlanPath.display().to_string(),

		Export:ExportPath.display().to_string(),

		Projection,

		Operation:Operation.len() as u32,

		Receipt:Receipt.len() as u32,

		Missing,

		Stale,

		Failed,

		Superseded,

		Foreign,

		Drifted,

		Unverified,
	})
}

/// Whether a receipt's artifact still holds the bytes its attempt recorded.
fn Verify(LandRoot:&Path, Bytes:&[u8]) -> Type<Verdict> {
	let Artifact = Field(Bytes, "Artifact")?;

	let Attempt = Field(Bytes, "Attempt")?;

	let Path = LandRoot.join(&Artifact);

	match std::fs::read(&Path) {
		Ok(Each) => {
			let Digest = Digest::Type::Fn(&Each).Text().to_string();

			match Digest == Attempt {
				true => Ok(Verdict::Match),

				false => Ok(Verdict::Drift),
			}
		},

		Err(_) => Ok(Verdict::Unreadable),
	}
}

/// One named field of a canonical record.
fn Field(Bytes:&[u8], Name:&str) -> Type<String> {
	let Value:serde_json::Value = match serde_json::from_slice(Bytes) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(Enum::Refused(format!(
				"a record does not decode: {Each}"
			)));
		},
	};

	match Value.get(Name).and_then(|Each| Each.as_str()) {
		Some(Each) => Ok(Each.to_string()),

		None => {
			Err(Enum::Refused(format!("a record has no string field `{Name}`")))
		},
	}
}
