//! # Provenance::Check::Verify::Fn_From_With_Shards: verify every provenance row and certificate and return the per-shard results
/// `Fn_From_With` returning the per-shard verification results beside the
/// findings; `Shards` lets a caller that already ran
/// `Provenance::Shard::Verify` reuse the same results without reading the
/// store member tables twice.
pub fn Fn(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Shards: Option<Vec<Shard::Shard_Result>>,
) -> Result<(Vec<Finding>, Vec<Shard::Shard_Result>), String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Findings: Vec<Finding> = Vec::new();

	let Shards = match Shards {
		Some(Shards) => Shards,

		None => {
			match Shard::Verify(Root, true) {
				Ok(Shards) => Shards,

				Err(Why) => {
					Findings.push(Finding::New(
						"Shard",
						Kind::ShardMismatch,
						Common::Profile::Layout::Build::StoreFile::Const,
						format!("per-shard verification: {Why}"),
						"",
					));

					Vec::new()
				},
			}
		},
	};

	let Shard_Roots: Vec<(String, String)> = Shards
		.iter()
		.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
		.collect();

	for Problem in Shard::Problems(&Shards) {
		let ID = match Problem.Shard.is_empty() {
			true => String::from("Shard/Partition"),

			false => format!("Shard/{}", Problem.Shard),
		};

		let Path = match Problem.Family.is_empty() {
			true => {
				String::from(Common::Profile::Layout::Build::StoreFile::Const)
			},

			false => {
				format!(
					"{}#{}",
					Common::Profile::Layout::Build::StoreFile::Const,
					Problem.Family
				)
			},
		};

		Findings.push(Finding::New(
			&ID,
			Kind::ShardMismatch,
			&Path,
			Problem.Reason,
			"",
		));
	}

	let mut Rows: Vec<(Spec::Struct, String)> = Vec::new();

	let mut Seen_IDs: BBTreeMap<String, ()> = BBTreeMap::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding::New(
				&Row.ID,
				Kind::DuplicateID,
				"",
				String::from("generator id is declared twice"),
				&Row.Regen,
			));
		}

		Rows.push((
			Spec::Struct {
				ID: Row.ID.clone(),

				Producer: Row.Producer.clone(),

				Version: Row.Version.clone(),

				Schema: Row.Schema.clone(),

				Certificate: Row.Certificate.clone(),

				Regen: Row.Regen.clone(),

				Policy: Row.Policy.clone(),

				Certificate_Policy: Row.CertificatePolicy.clone(),

				Gate: Row.Gate.clone(),

				Inputs: Row.Inputs.clone(),

				Outputs: Row.Outputs.clone(),
			},
			Row.Source.clone(),
		));
	}

	for Row in &Ledger.Artifacts {
		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding::New(
				&Row.ID,
				Kind::DuplicateID,
				"",
				String::from("artifact id is declared twice"),
				&Row.Regen,
			));
		}

		Rows.push((
			Spec::Struct {
				ID: Row.ID.clone(),

				Producer: Row.Producer.clone(),

				Version: Row.Version.clone(),

				Schema: Row.Schema.clone(),

				Certificate: Row.Certificate.clone(),

				Regen: Row.Regen.clone(),

				Policy: Row.Policy.clone(),

				Certificate_Policy: Row.CertificatePolicy.clone(),

				Gate: Row.Gate.clone(),

				Inputs: Row.Inputs.clone(),

				Outputs: Row.Outputs.clone(),
			},
			Row.Source.clone(),
		));
	}

	// One digest session is shared by the metadata/certificate pass and the
	// recorded-manifest comparison pass below: each declared input, output,
	// section, file, directory and glob is hashed once for the whole check.
	let Session = ::Generator::Provenance::Digest::Session::Struct::New(Root, Snapshot);

	// The full/release bypass scope is thread-local and rayon workers do not
	// inherit it; capture it before dispatch and re-enter on each worker so
	// certificate probe/record stay no-ops during full runs.
	let Bypass = crate::Validate::Incremental::Bypass_Active();

	// Each row's metadata and certificate freshness check reads only its own
	// certificate and declared inputs/outputs, so the rows run concurrently on
	// the shared Maintain rayon pool; the findings are folded in ledger order
	// before the final deterministic (ID, Kind, Path) sort and dedup. The
	// parsed certificate is returned so the comparison pass never re-reads it.
	let Validated: Vec<Vec<Finding>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rows, |(Spec, Source)| {
			let _Bypass =
				crate::Validate::Incremental::Bypass_Scope::Inherit(Bypass);

			let mut Local: Vec<Finding> = Vec::new();

			Validate_Metadata::Fn(
				Root,
				Spec,
				Source,
				&mut Local,
				&Session,
				&Shard_Roots,
			);

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Local)
		})
		.unwrap_or_else(|_| {
			Rows.iter()
				.map(|(Spec, Source)| {
					let mut Local: Vec<Finding> = Vec::new();

					Validate_Metadata::Fn(
						Root,
						Spec,
						Source,
						&mut Local,
						&Session,
						&Shard_Roots,
					);

					Local
				})
				.collect()
		});

	for Local in Validated {
		Findings.extend(Local);
	}

	Findings.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Findings.dedup();

	Ok((Findings, Shards))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Provenance::Check::{Finding, Kind};
use crate::Provenance::Shard;

use super::{Spec, Validate_Metadata};