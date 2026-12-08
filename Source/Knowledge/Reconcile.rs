//! # Knowledge::Reconcile: a Plan against the Export that claims it
//!
//! ## What this is
//!
//! Reads the Plan's operation records and the Export's receipts, and states the
//! two differences that matter: an operation with no receipt, and a receipt for
//! an operation the Plan no longer carries.
//!
//! ## Why it exists
//!
//! The generator writes both, but a build is a separate producer and a
//! regeneration is a separate run. Without this comparison, "the Export exists"
//! and "the Export describes this Plan" are indistinguishable - which is how a
//! stale receipt gets cited as evidence.
//!
//! ## What it refuses
//!
//! - A missing file: either database absent is a refusal, not an empty result.
//! - A scope mix-up: the Plan is opened as a Plan and the Export as an Export.
//! - A guessed operation: the join is the `Identity` and `Operation` fields,
//!   read from the records themselves.

use std::{collections::HashSet, path::Path};

use super::{Reader, Record, Scope, Table};
use crate::Runtime::Error::{Enum, Result::Type};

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

	let Plan = Reader::Fn(&PlanPath, Scope::Enum::Plan)?;

	let Export = Reader::Fn(&ExportPath, Scope::Enum::Export)?;

	let Operation = Plan.Each(Table::Operation)?;

	let Receipt = Export.Each(Table::Receipt)?;

	let mut Identities:Vec<String> = Vec::new();

	for (_, Bytes) in &Operation {
		Identities.push(Field(Bytes, "Identity")?);
	}

	// A receipt satisfies an operation only when it reports success; the join
	// is over sets, so the comparison stays linear as both sides grow.
	let mut Satisfied:HashSet<String> = HashSet::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Failed:Vec<String> = Vec::new();

	for (_, Bytes) in &Receipt {
		let Name = Field(Bytes, "Operation")?;

		let Status = Field(Bytes, "Status")?;

		Names.push(Name.clone());

		match Status.as_str() {
			"Generated" | "Unchanged" => {
				Satisfied.insert(Name);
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
	let (Superseded, Failed):(Vec<String>, Vec<String>) =
		Failed.into_iter().filter(|Each| Carried.contains(Each)).partition(
			|Each| Satisfied.contains(Each),
		);

	Ok(Record::Reconciliation::Type {
		Plan:PlanPath.display().to_string(),

		Export:ExportPath.display().to_string(),

		Operation:Operation.len() as u32,

		Receipt:Receipt.len() as u32,

		Missing,

		Stale,

		Failed,

		Superseded,
	})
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
