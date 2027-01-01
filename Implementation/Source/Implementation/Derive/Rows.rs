//! # Implementation::Derive::Rows: project the implementation-state ledger into typed derived rows
//!
//! ## Contract
//!
//! - `Fn(&Ledger) -> Vec<Store::Derived::Row::DerivedRowType>`: one
//!   `Derived::ImplementationState` row per ledger entry: metadata, states,
//!   transitions, invariants, sources, module trees, counts, per-entity rows,
//!   missing ids, in-flight changes, candidates, verification and completed
//!   changes. Every row is keyed by `<Section>/<Index>` (the ledger keeps
//!   document order; row ids are not unique) and carries only typed columns
//!   declared by the `ImplementationState` schema.
//! - `Publish(&LandRoot, &[Flight]) -> Result<usize, String>`: derive once and
//!   replace the `ImplementationState` kind in `Target/Knowledge.redb`.
//! - `Publish` is the `Maintain.Implementation` stage: it builds the stage
//!   identity from `Declared::Identity` (the declared input list digest,
//!   logical Rest fact row digests, serialized `InFlight`, registry owner
//!   version and stage configuration), probes `Hosted::Stage::Cache` with
//!   `Provenance::Digest::Declared_Outputs_Current` on
//!   `Target/Knowledge.redb#DerivedImplementationState` before calling
//!   `Derive::Fn::Fn`, and returns `Ok(0)` with telemetry
//!   `Hit`/`Current`/`Changed:false` on a hit. On a write-path miss the
//!   recorded section object is verified and restored through
//!   `Provenance::Digest::Restore_Stage_Section` (decode, replace the typed
//!   kind, re-read and re-verify the section digest) before the derivation
//!   runs; a miss runs the existing derivation and `Store::Derived::Replace`
//!   and records the section bytes through `Record_With`; a missing or corrupt
//!   object, changed input, changed generator version, changed configuration or
//!   disabled cache therefore always re-derives.
//!
//! ## Limits
//!
//! - Replaces the whole kind; no JSON artifact is written.
//! - `InFlight` rows are only present when the caller supplies an active change
//!   overlay; the gate and CLI pass an empty slice.
//! - The cache is advisory and stores the stage marker plus the verified
//!   canonical section bytes under
//!   `Hosted::Stage::Cache::Manager_Of(LandRoot)`; it only writes the section
//!   through `Store::Derived::Replace` after a verified object
//!   decode/round-trip and re-reads the section digest. A marker records the
//!   declared output list; an absent output carries an empty digest so the next
//!   probe reports `Output_Missing`.

/// Project one derived ledger into typed `Derived::ImplementationState` rows.
pub fn Fn(Ledger:&Ledger) -> Vec<Store::Derived::Row::DerivedRowType> {

	let Row = |Key:String, Values:Vec<Store::Derived::Column::DerivedColumn>| {
		Store::Derived::Row::DerivedRowType {
			Kind:Store::Derived::Kind::DerivedKindEnum::ImplementationState,

			Key,

			Values,

			Provenance:
				"Maintain.Derive.Implementation@Land.ImplementationState/1"
					.to_string(),

			Source_Digest:String::new(),
		}
	};

	let mut Out:Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	Out.push(Row(
		String::from("Meta/Schema"),

		vec![Text("Section", "Meta"), Text("Schema", &Ledger.Schema)],
	));

	Out.push(Row(
		String::from("Meta/Basis"),

		vec![Text("Section", "Meta"), Text("Basis", &Ledger.Basis)],
	));

	Out.push(Row(
		String::from("Meta/Revision"),

		vec![Text("Section", "Meta"), Text("Revision", &Ledger.Revision)],
	));

	for (Index, Each) in Ledger.States.iter().enumerate() {
		Out.push(Row(
			format!("State/{Index:04}"),

			vec![
				Text("Section", "State"),

				Text("Name", &Each.Name),

				Text("Meaning", &Each.Meaning),
			],
		));
	}

	for (Index, Each) in Ledger.Transitions.iter().enumerate() {
		Out.push(Row(
			format!("Transition/{Index:04}"),

			vec![
				Text("Section", "Transition"),

				Text("From", &Each.From),

				Text("Event", &Each.Event),

				Text("To", &Each.To),

				Text("Guard", &Each.Guard),
			],
		));
	}

	for (Index, Each) in Ledger.Invariants.iter().enumerate() {
		Out.push(Row(
			format!("Invariant/{Index:04}"),

			vec![Text("Section", "Invariant"), Text("Text", Each)],
		));
	}

	for (Index, Each) in Ledger.Sources.iter().enumerate() {
		Out.push(Row(
			format!("Source/{Index:04}"),

			vec![
				Text("Section", "Source"),

				Text("SourceID", &Each.ID),

				Text("SourceKind", &Each.Kind),

				Text("SourcePath", &Each.Path),

				Unsigned("SourceRows", Each.Rows),

				Text("SourceRole", &Each.Role),
			],
		));
	}

	for (Index, Each) in Ledger.ModuleTrees.iter().enumerate() {
		Out.push(Row(
			format!("ModuleTree/{Index:04}"),

			vec![
				Text("Section", "ModuleTree"),

				Text("Module", &Each.Module),

				Text("Directory", &Each.Directory),

				Text("Family", &Each.Family),

				Unsigned("Implemented", Each.Implemented),

				Unsigned("Missing", Each.Missing),

				Unsigned("SurfaceRows", Each.SurfaceRows),

				Text("Note", &Each.Note),
			],
		));
	}

	let Counts = &Ledger.Counts;

	Out.push(Row(
		String::from("Count/Total"),

		vec![
			Text("Section", "Count"),

			Text("CountName", "Total"),

			Unsigned("CountValue", Counts.Total),
		],
	));

	Out.push(Row(
		String::from("Count/InFlight"),

		vec![
			Text("Section", "Count"),

			Text("CountName", "InFlight"),

			Unsigned("CountValue", Counts.InFlight),
		],
	));

	for (Family, Map) in [
		("ByState", &Counts.ByState),

		("ByStage", &Counts.ByStage),

		("ByKind", &Counts.ByKind),

		("ByProvider", &Counts.ByProvider),

		("Pins", &Counts.Pins),
	] {
		for (Name, Value) in Map {
			Out.push(Row(
				format!("Count/{Family}/{Name}"),

				vec![
					Text("Section", "Count"),

					Text("CountName", &format!("{Family}/{Name}")),

					Unsigned("CountValue", *Value),
				],
			));
		}
	}

	for (Index, Each) in Ledger.Rows.iter().enumerate() {
		Out.push(Row(
			format!("Row/{Index:05}"),

			vec![
				Text("Section", "Row"),

				Text("ID", &Each.ID),

				Text("Kind", &Each.Kind),

				Text("State", &Each.State),

				Text("Stage", &Each.Stage),

				Text("Provider", &Each.Provider),

				Text("Owner", &Each.Owner),

				Text("Path", &Each.Path),

				Strings("Evidence", &Each.Evidence),

				Flag("InFlight", Each.InFlight),

				Text("Task", &Each.Task),
			],
		));
	}

	for (Index, Each) in Ledger.Missing.iter().enumerate() {
		Out.push(Row(
			format!("Missing/{Index:04}"),

			vec![Text("Section", "Missing"), Text("Text", Each)],
		));
	}

	for (Index, Each) in Ledger.InFlight.iter().enumerate() {
		Out.push(Row(
			format!("InFlight/{Index:04}"),

			vec![
				Text("Section", "InFlight"),

				Text("Task", &Each.Task),

				Text("Agent", &Each.Agent),

				Text("State", &Each.State),

				Strings("Scope", &Each.Scope),

				Strings("Affects", &Each.Affects),
			],
		));
	}

	for (Index, Each) in Ledger.Candidates.iter().enumerate() {
		Out.push(Row(
			format!("Candidate/{Index:04}"),

			vec![
				Text("Section", "Candidate"),

				Text("ID", &Each.ID),

				Text("Declaration", &Each.Declaration),

				Text("Path", &Each.Path),

				Unsigned("RowCount", Each.Rows),

				Strings("DerivedFrom", &Each.DerivedFrom),

				Text("Candidate", &Each.Candidate),

				Text("Owner", &Each.Owner),

				Text("Status", &Each.Status),
			],
		));
	}

	Out.push(Row(
		String::from("Verification"),

		vec![
			Text("Section", "Verification"),

			Text("Mode", &Ledger.Verification.Mode),

			Strings("Checked", &Ledger.Verification.Checked),

			Strings("Findings", &Ledger.Verification.Findings),
		],
	));

	for (Index, Each) in Ledger.Completed.iter().enumerate() {
		Out.push(Row(
			format!("Completed/{Index:04}"),

			vec![
				Text("Section", "Completed"),

				Text("Task", &Each.Task),

				Text("Note", &Each.Note),
			],
		));
	}

	Out
}

/// Derive the ledger and replace the `ImplementationState` kind in the store.
///
/// # Errors
///
/// Returns `Err` when the derivation fails or the store refuses the rows.
pub fn Publish(LandRoot:&Path, InFlight:&[Flight]) -> Result<usize, String> {

	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Identity = match crate::Declared::Identity(LandRoot, InFlight) {
				Ok(Identity) => Identity,

				Err(Why) => {
					return (
						Err(Why),

						Hosted::Stage::Cache_Status::Uncached,

						Hosted::Stage::Why_Rebuilt::Uncacheable,

						None,

						None,
					);
				},
			};

			let Input_Digest = Identity.Input_Digest.clone();

			let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

			let Decision = Hosted::Stage::Cache::Probe_Restore_With(
				&Manager,

				LandRoot,

				&Identity,

				|Outputs| {
					::Generator::Provenance::Digest::Declared_Outputs_Current(
						LandRoot, Outputs,
					)
				},

				|Output, Bytes| {
					::Generator::Provenance::Digest::Restore_Stage_Section(
						LandRoot, Output, Bytes,
					)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(0),

					Hosted::Stage::Cache_Status::Hit,

					Hosted::Stage::Why_Rebuilt::Current,

					Some(Input_Digest),

					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Ledger = match super::Fn::Fn(LandRoot, InFlight) {
				Ok(Ledger) => Ledger,

				Err(Why) => {
					return (
						Err(Why),

						Cache,

						Hosted::Stage::Why_Rebuilt::Unknown,

						Some(Input_Digest),

						None,
					);
				},
			};

			let Rows = Fn(&Ledger);

			let Store_Path =
				LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

			if let Some(Parent) = Store_Path.parent() {
				if let Err(Why) = std::fs::create_dir_all(Parent) {
					return (
						Err(format!(
							"implementation: cannot create store directory `{}`: {Why}",

							Parent.display()
						)),

						Cache,

						Hosted::Stage::Why_Rebuilt::Unknown,

						Some(Input_Digest),

						None,
					);
				}
			}

			let Outcome = Store::Derived::Replace::Fn(
				&Store_Path,

				Store::Derived::Kind::DerivedKindEnum::ImplementationState,

				&Rows,
			);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
					LandRoot,

					&[crate::Declared::Output],
				);

				let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					crate::Declared::Stage,

					&Identity,

					&Digest,

					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record_With(
					&Manager,

					LandRoot,

					&Identity,

					&Marker,

					|Output| {
						::Generator::Provenance::Digest::Read_Stage_Section(
							LandRoot, Output,
						)
					},
				);

				Output_Digest = Some(Digest);
			}

			(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Rows) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Rows > 0);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,

				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		crate::Declared::Stage,

		"Element/Maintain/Implementation/Source/Implementation/Derive/Rows.rs",

		Measured,

		Detail,
	);

	Outcome
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {

	Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value }
}

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()))
}

fn Unsigned(Name:&str, Value:usize) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64))
}

fn Flag(Name:&str, Value:bool) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::Flag(Value))
}

fn Strings(Name:&str, Value:&[String]) -> Store::Derived::Column::DerivedColumn {

	Column(Name, Store::Derived::Value::DerivedValueEnum::TextList(Value.to_vec()))
}

use std::path::Path;

use crate::Record::{
	Document::Ledger::DocumentLedger as Ledger,
	State::Flight::StateFlight as Flight,
};
