//! # Knowledge::Reconcile: a Plan against the Export that claims it
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Type<Record::Reconciliation::Type>`: compares the Plan's
//!   `Operation` records with the Export's `Receipt` records under
//!   `Target/Knowledge/{Plan,Export}/IPC.redb`, returning Missing, Stale,
//!   Failed, Superseded, Foreign, Legacy, Drifted and Unverified lists.
//! - `Projection(LandRoot) -> Type<String>`: returns the `Family#Generation`
//!   projection the Plan requires.
//! - `Generation(Name, Operation) -> String`: digests the family name and the
//!   sorted operation records.
//! - `MUST` verify an artifact's bytes against the receipt's recorded `Attempt`
//!   before the receipt can satisfy an operation (mechanism: `Verify` returns
//!   `Verdict`).
//! - Refuses a missing Plan or Export file (mechanism: `Result` returns
//!   `Enum::Refused`), a wrong scope (mechanism: `Reader::Fn` returns
//!   `Result`), and an undecodable record or missing string field (mechanism:
//!   `Field` returns `Result`).
//!
//! ## Limits
//!
//! - Does not verify receipts whose projection is foreign or a bare legacy
//!   family name; it reports them separately.
//! - Omits a failed receipt whose operation is no longer carried by the Plan.
//! - Only `Generated` and `Unchanged` receipt statuses are verified; other
//!   statuses are reported as failed.
//!
//! Cohesive mechanism: `Fn`, `Projection` and `Generation` share the
//! Plan/Export reconciliation model; `Verify` and `Field` are its private
//! helpers.

use std::{collections::HashSet, path::Path};

use Tabular::Table;

use super::{Reader, Record, Scope};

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
///
/// # Errors
///
/// Returns `Enum::Refused` when either database is missing, a record does not
/// decode or lacks a string field, and propagates `Reader` errors for a wrong
/// scope or unreadable database.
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

	// The projection name is a family, not a generation: two `IPC.redb` files
	// with different selected records are different Plans, and a receipt from
	// one must not satisfy the other. The generation is a digest over the
	// Plan's own operation records, so it moves when the selection moves.
	let Family = PlanPath
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_string();

	let Plan = Reader::Fn(&PlanPath, Scope::Enum::Plan)?;

	let Export = Reader::Fn(&ExportPath, Scope::Enum::Export)?;

	let Operation = Plan.Each(Table::Operation)?;

	let Receipt = Export.Each(Table::Receipt)?;

	let Generation = Generation(&Family, &Operation);

	let Projection = format!("{}#{}", Family, Generation);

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

	let mut Legacy:Vec<String> = Vec::new();

	let mut Drifted:Vec<String> = Vec::new();

	let mut Unverified:Vec<String> = Vec::new();

	for (_, Bytes) in &Receipt {
		let Name = Field(Bytes, "Operation")?;

		let Status = Field(Bytes, "Status")?;

		Names.push(Name.clone());

		let Named = Field(Bytes, "Projection")?;

		match Named == Projection {
			true => {},

			false => {
				// A bare name is a v1 receipt: it cannot identify a generation,
				// so it is reported rather than trusted.
				match Named == Family {
					true => {
						Legacy.push(Name);
					},

					false => {
						Foreign.push(Name);
					},
				}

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
		Drifted,

		Export:ExportPath.display().to_string(),

		Failed,

		Foreign,

		Legacy,

		Missing,

		Operation:Operation.len() as u32,

		Plan:PlanPath.display().to_string(),

		Projection,

		Receipt:Receipt.len() as u32,

		Stale,

		Superseded,

		Unverified,
	})
}

/// The projection a receipt must name for this Plan, generation included.
///
/// # Errors
///
/// Propagates `Reader` errors when the Plan database is missing, unreadable, or
/// has the wrong scope.
pub fn Projection(LandRoot:&Path) -> Type<String> {

	let PlanPath = LandRoot.join("Target/Knowledge/Plan/IPC.redb");

	let Name = PlanPath
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_string();

	let Plan = Reader::Fn(&PlanPath, Scope::Enum::Plan)?;

	let Operation = Plan.Each(Table::Operation)?;

	Ok(format!("{}#{}", Name, Generation(&Name, &Operation)))
}

/// The generation of a Plan: a digest over its own selected records.
///
/// The name says which family this is; the generation says which selection.
pub fn Generation(Name:&str, Operation:&[(String, Vec<u8>)]) -> String {

	let mut Sorted:Vec<(&String, &Vec<u8>)> =
		Operation.iter().map(|(Key, Value)| (Key, Value)).collect();

	Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

	let mut Canonical = String::new();

	Canonical.push_str(Name);

	Canonical.push('\n');

	for (Key, Value) in Sorted {
		Canonical.push_str(Key);

		Canonical.push('\n');

		Canonical.push_str(&Digest::Type::Fn(Value).Text().to_string());

		Canonical.push('\n');
	}

	Digest::Type::Fn(Canonical.as_bytes()).Text().to_string()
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

	let Value:serde_json::Value =
		M!(Take_Ok(serde_json::from_slice(Bytes), Each, Each, {
			return Err(Enum::Refused(format!(
				"a record does not decode: {Each}"
			)));
		}));

	match Value.get(Name).and_then(|Each| Each.as_str()) {
		Some(Each) => Ok(Each.to_string()),

		None => {
			Err(Enum::Refused(format!("a record has no string field `{Name}`")))
		},
	}
}
