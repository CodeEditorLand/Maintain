//! # Knowledge::Reconcile::Fn: compare the Plan and the Export under the Land root

/// Compare the Plan and the Export under the Land root.
///
/// # Errors
///
/// Returns `Enum::Refused` when either database is missing, a record does not
/// decode or lacks a string field, and propagates `Reader` errors for a wrong
/// scope or unreadable database.
pub fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<Record::Reconciliation::RecordReconciliation> {
	let PlanPath = LandRoot.join("Target/Knowledge/Plan/IPC.redb");

	let ExportPath = LandRoot.join("Target/Knowledge/Export/IPC.redb");

	for Each in [&PlanPath, &ExportPath] {
		match Each.exists() {
			true => {},

			false => {
				return Err(RuntimeErrorEnum::Refused(format!(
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

	let Plan = Reader::Fn::Fn(&PlanPath, Scope::KnowledgeScopeEnum::Plan)?;

	let Export =
		Reader::Fn::Fn(&ExportPath, Scope::KnowledgeScopeEnum::Export)?;

	let Operation = Plan.Each(OperationTable)?;

	let Receipt = Export.Each(ReceiptTable)?;

	let Generation = super::Generation::Fn(&Family, &Operation);

	let Projection = format!("{}#{}", Family, Generation);

	let mut Identities: Vec<String> = Vec::new();

	for (_, Bytes) in &Operation {
		Identities.push(super::Field::Fn(Bytes, "Identity")?);
	}

	// A receipt satisfies an operation only when it names this projection and
	// its artifact still hashes to the recorded attempt; the join is over sets,
	// so the comparison stays linear as both sides grow.
	let mut Satisfied: BBTreeSet<String> = BBTreeSet::new();

	let mut Names: Vec<String> = Vec::new();

	let mut Failed: Vec<String> = Vec::new();

	let mut Foreign: Vec<String> = Vec::new();

	let mut Legacy: Vec<String> = Vec::new();

	let mut Drifted: Vec<String> = Vec::new();

	let mut Unverified: Vec<String> = Vec::new();

	for (_, Bytes) in &Receipt {
		let Name = super::Field::Fn(Bytes, "Operation")?;

		let Status = super::Field::Fn(Bytes, "Status")?;

		Names.push(Name.clone());

		let Named = super::Field::Fn(Bytes, "Projection")?;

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
				match super::Verify::Fn(LandRoot, Bytes)? {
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

	let Carried: BBTreeSet<&str> =
		Identities.iter().map(String::as_str).collect();

	let Missing: Vec<String> = Identities
		.iter()
		.filter(|Each| !Satisfied.contains(*Each))
		.cloned()
		.collect();

	let Stale: Vec<String> = Names
		.iter()
		.filter(|Each| !Carried.contains(Each.as_str()))
		.cloned()
		.collect();

	// A failed attempt whose operation later succeeded is history, not a
	// defect: the operation has a selected successful receipt.
	let (Superseded, Failed): (Vec<String>, Vec<String>) = Failed
		.into_iter()
		.filter(|Each| Carried.contains(Each.as_str()))
		.partition(|Each| Satisfied.contains(Each));

	Ok(Record::Reconciliation::RecordReconciliation {
		Drifted,

		Export: ExportPath.display().to_string(),

		Failed,

		Foreign,

		Legacy,

		Missing,

		Operation: Operation.len() as u32,

		Plan: PlanPath.display().to_string(),

		Projection,

		Receipt: Receipt.len() as u32,

		Stale,

		Superseded,

		Unverified,
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use Tabular::Storage::Table::Structure::Record::{
	Operation::Const as OperationTable,
	Receipt::Const as ReceiptTable,
};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Knowledge::{Reader, Record, Scope};

use super::Verdict::ReconcileVerdictEnum as Verdict;
