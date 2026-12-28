//! # Derive::Implementation::Derive::Rows: project the implementation-state ledger into typed derived rows
//!
//! ## Contract
//!
//! - `Fn(&Ledger) -> Vec<Store::Derived::Row::Type>`: one
//!   `Derived::ImplementationState` row per ledger entry: metadata, states,
//!   transitions, invariants, sources, module trees, counts, per-entity rows,
//!   missing ids, in-flight changes, candidates, verification and completed
//!   changes. Every row is keyed by `<Section>/<Index>` (the ledger keeps
//!   document order; row ids are not unique) and carries only typed columns
//!   declared by the `ImplementationState` schema.
//! - `Publish(&LandRoot, &[Flight]) -> Result<usize, String>`: derive once and
//!   replace the `ImplementationState` kind in `Target/Knowledge.redb`.
//!
//! ## Limits
//!
//! - Replaces the whole kind; no JSON artifact is written.
//! - `InFlight` rows are only present when the caller supplies an active change
//!   overlay; the gate and CLI pass an empty slice.

/// Project one derived ledger into typed `Derived::ImplementationState` rows.
pub fn Fn(Ledger:&Ledger) -> Vec<Store::Derived::Row::Type> {

	let Provenance = "Maintain.Implementation@Land.ImplementationState/1";

	let Row = |Key:String, Values:Vec<Store::Derived::Column::Type>| {
		Store::Derived::Row::Type {
			Kind:Store::Derived::Kind::Enum::ImplementationState,

			Key,

			Values,

			Provenance:Provenance.to_string(),

			Source_Digest:String::new(),
		}
	};

	let mut Out:Vec<Store::Derived::Row::Type> = Vec::new();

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

				Unsigned("WaterRows", Each.WaterRows),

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

	let Ledger = super::Fn::Fn(LandRoot, InFlight)?;

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"implementation: cannot create store directory `{}`: {Why}",

				Parent.display()
			)
		})?;
	}

	Store::Derived::Replace::Fn(
		&Store_Path,

		Store::Derived::Kind::Enum::ImplementationState,

		&Fn(&Ledger),
	)
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {

	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Text(Name:&str, Value:&str) -> Store::Derived::Column::Type {

	Column(Name, Store::Derived::Value::Enum::Text(Value.to_string()))
}

fn Unsigned(Name:&str, Value:usize) -> Store::Derived::Column::Type {

	Column(Name, Store::Derived::Value::Enum::Unsigned(Value as u64))
}

fn Flag(Name:&str, Value:bool) -> Store::Derived::Column::Type {

	Column(Name, Store::Derived::Value::Enum::Flag(Value))
}

fn Strings(Name:&str, Value:&[String]) -> Store::Derived::Column::Type {

	Column(Name, Store::Derived::Value::Enum::TextList(Value.to_vec()))
}

use std::path::Path;

use crate::Derive::Implementation::Record::{
	Document::Ledger::Struct as Ledger,
	State::Flight::Struct as Flight,
};
