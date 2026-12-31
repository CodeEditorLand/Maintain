//! # Derivation::Functionality: publish the canonical FunctionalityRegistry rows to Store::Derived
//!
//! ## Contract
//!
//! - `Rows() -> Result<Vec<Store::Derived::Row::DerivedRowType>, String>`: validates
//!   `Maintain::Functionality::Catalog/Validate` and projects every canonical
//!   `Carrier::Functionality` row into one `Kind::FunctionalityRegistry` row keyed by
//!   its `ID` with canonical slot columns `ID`, `Name`, `Family`, `Plane`, `Owner`,
//!   `Primitive`, `Source`, `Generation`, `State`, `Capabilities`, `Weight`,
//!   `Evidence`, `Surface`; provenance `Maintain.Functionality@Land.FunctionalityRegistry/1`.
//! - `Publish(Store_Path) -> Result<usize, String>`: publishes the rows through
//!   `Store::Derived::Publish::Fn` (write-if-changed by the store owner) and
//!   returns the row count.
//!
//! ## Limits
//!
//! - Producer only; catalog/registry derivation registration, generator row and
//!   Rust/TS projections are wired by the follow-up task.

/// Builds the typed `FunctionalityRegistry` Derived rows.
pub fn Rows() -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Catalog = crate::Functionality::Catalog()?;

	crate::Functionality::Validate()?;

	let mut Out:Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Row in Catalog.Rows() {
		let Body = &Row.Body;

		let Capabilities:Vec<&'static str> =
			Body.Capabilities.iter().map(|Each| Each.As_Str()).collect();

		Out.push(Store::Derived::Row::DerivedRowType {
			Kind:Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry,

			Key:Body.ID.clone(),

			Values:vec![
				Text("ID", &Body.ID),
				Text("Name", &Body.Name),
				Text("Family", Body.Family.As_Str()),
				Text("Plane", Body.Plane.As_Str()),
				Text("Owner", &Body.Owner),
				Text("Primitive", Body.Primitive.As_Str()),
				Text("Source", &Body.Source),
				Text("Generation", Body.Generation.As_Str()),
				Text("State", Body.State.As_Str()),
				List("Capabilities", &Capabilities),
				Unsigned("Weight", Body.Weight as usize),
				Text("Evidence", &Body.Evidence),
				Text("Surface", &Body.Surface),
			],

			Provenance:String::from("Maintain.Functionality@Land.FunctionalityRegistry/1"),

			Source_Digest:String::new(),
		});
	}

	Ok(Out)
}

/// Publishes the canonical `FunctionalityRegistry` rows through `Store::Derived::Publish::Fn`.
pub fn Publish(Store_Path:&Path) -> Result<usize, String> {
	let Rows = Rows()?;

	Store::Derived::Publish::Fn(Store_Path, &Rows)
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

fn List(Name:&str, Values:&[&str]) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::TextList(
			Values.iter().map(|Each| (*Each).to_string()).collect(),
		),
	)
}

use std::path::Path;
