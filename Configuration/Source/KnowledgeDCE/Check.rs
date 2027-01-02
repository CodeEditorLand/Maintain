//! # KnowledgeDCE::Check: recompute in memory and compare against the store
//!
//! ## Contract
//!
//! - `Fn(Root, RunResult) -> Freshness`: hand one
//!   `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift engine: the
//!   `Certificate.json` and `RouteDispatch.ts` artifacts, their owned output
//!   directory and the typed `DerivedKnowledgeDCEPlan` /
//!   `DerivedKnowledgeDCEState` rows read from `Target/Knowledge.redb` are
//!   compared against the recomputed machine result; both kinds are read
//!   through one verified `Store::Derived::Read::Snapshot`. The engine reports
//!   one problem string per stale, missing or extra artifact or row.
//! - `MUST NOT` write anything.
//!
//! ## Limits
//!
//! - Reads the store and the files again rather than trusting the run's own
//!   write flags, so `--Check` works without a prior write pass.
//! - An unreadable store row set is reported as a problem instead of being
//!   treated as an empty table.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// The freshness verdict of one `--Check` run.
#[derive(Clone, Debug)]
pub struct Freshness {
	pub Fresh: bool,

	pub Problems: Vec<String>,
}

/// Canonical row map for one typed derived row set: row key -> encoded row
/// bytes as lowercase hex (`Store::Derived::Codec::Encode`).
fn Row_Map(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> BBTreeMap<String, String> {
	Rows.iter()
		.map(|Row| {
			let Text = match Store::Derived::Codec::Encode(Row) {
				Ok(Bytes) => Hosted::Hex::Fn(&Bytes),

				Err(Why) => format!("<invalid-row:{Why}>"),
			};

			(Row.Key.clone(), Text)
		})
		.collect()
}

/// Compare the on-disk artifacts and stored typed rows against the recomputed
/// result through the shared drift engine.
pub fn Fn(Root: &Path, RunResult: &RunOutcome) -> Freshness {
	let mut Problems: Vec<String> = Vec::new();

	let Plan_Digest =
		::Generator::KnowledgeDCE::JSON::SHA256(&RunResult.Texts.Plan);

	let mut Row_Sets: Vec<Hosted::Derivation::Drift::RowSet::Struct> = Vec::new();

	// Read both KnowledgeDCE kinds through one verified Store::Derived read
	// transaction.
	let Snapshot = super::Rows::Open_Snapshot(Root);

	match &Snapshot {
		Err(Why) => {
			Problems.push(format!(
				"DerivedKnowledgeDCEPlan rows are unreadable: {Why}"
			))
		},

		Ok(Open) => {
			let Read =
				match Open {
					Some(Snapshot) => super::Rows::Read_Kind_From(
						Snapshot,
						Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEPlan,
					),

					None => Ok(None),
				};

			match Read {
				Err(Why) => {
					Problems.push(format!(
						"DerivedKnowledgeDCEPlan rows are unreadable: {Why}"
					))
				},

				Ok(Actual) => {
					Row_Sets.push(
						Hosted::Derivation::Drift::RowSet::Struct::New(
							"DerivedKnowledgeDCEPlan",
						)
						.With_Expected(Row_Map(&super::Rows::Plan_Rows(
							&RunResult.Plan,
							&Plan_Digest,
						)))
						.With_Actual(Row_Map(Actual.as_deref().unwrap_or(&[]))),
					)
				},
			}
		},
	}

	match &Snapshot {
		Err(Why) => {
			Problems.push(format!(
				"DerivedKnowledgeDCEState rows are unreadable: {Why}"
			))
		},

		Ok(Open) => {
			let Read = match Open {
				Some(Snapshot) => super::Rows::Read_Kind_From(
					Snapshot,
					Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEState,
				),

				None => Ok(None),
			};

			match Read {
				Err(Why) => {
					Problems.push(format!(
						"DerivedKnowledgeDCEState rows are unreadable: {Why}"
					))
				},

				Ok(Actual) => {
					Row_Sets.push(
						Hosted::Derivation::Drift::RowSet::Struct::New(
							"DerivedKnowledgeDCEState",
						)
						.With_Expected(Row_Map(&super::Rows::State_Rows(
							&RunResult.State,
							&Plan_Digest,
						)))
						.With_Actual(Row_Map(Actual.as_deref().unwrap_or(&[]))),
					)
				},
			}
		},
	}

	drop(Snapshot);

	Problems.extend(
		Hosted::Derivation::Drift::Declaration::Verify::Fn(
			&Hosted::Derivation::Drift::Declaration::Struct::New(
				Root,
				&Hosted::Provenance::Emit::Generator::New(
					::Generator::KnowledgeDCE::Contract::Generator,
					::Generator::KnowledgeDCE::Contract::Domain_Version,
					::Generator::KnowledgeDCE::Contract::Domain_ID,
					::Generator::KnowledgeDCE::Contract::Regen,
				),
			)
			.With_Label("knowledge-dce artifact")
			.With_Outputs(vec![
				Hosted::Derivation::Artifact::New(
					RunResult.Paths.Certificate.clone(),
					RunResult.Texts.Certificate.clone(),
				),
				Hosted::Derivation::Artifact::New(
					RunResult.Paths.RouteDispatch.clone(),
					RunResult.Texts.RouteDispatch.clone(),
				),
			])
			.With_Scopes(&[
				::Generator::KnowledgeDCE::Contract::ArtifactDirectory,
			])
			.With_Rows(Row_Sets),
		)
		.Messages(),
	);

	Freshness { Fresh: Problems.is_empty(), Problems }
}

use super::Run::RunOutcome;
