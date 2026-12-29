//! # Registry::Projection: the typed `DerivedGenerationRegistry` row projection
//!
//! ## Contract
//!
//! - `Rows()`: projects the typed `Registry` tables into
//!   `Store::Derived::Kind::Enum::GenerationRegistry` rows: a `Header` row
//!   (`Schema:Generation_Schema`), `Owner/<Name>`, `Generator/<ID>`,
//!   `Artifact/<ID>`, `Finding/<ID>`, `Overlap/<Path>` and `SpliceAllow/<Path>`
//!   rows. Every row carries `Provenance:"Maintain.Registry@Land.Generation/1"`
//!   and an empty `Source_Digest`; `Order` preserves committed ledger order.
//! - `From_Rows(&[Row])`: rebuilds the owned `Registry::Ledger::Struct` view
//!   from published rows for drift checks; missing columns decode as empty.
//! - `Publish(Root)`: publishes the rows through `Store::Derived::Publish::Fn`
//!   only when the previous rows differ; answers whether they changed.
//!
//! ## Limits
//!
//! - A regenerable projection of the typed tables, never a second owner;
//!   Exchange reads these rows because it must not import Maintain.

/// Build the typed `DerivedGenerationRegistry` rows from the registry tables.
pub fn Rows() -> Vec<Store::Derived::Row::Type> {
	let mut Out:Vec<Store::Derived::Row::Type> = Vec::new();

	Out.push(Row(
		"Header",
		vec![Text("Kind", "Header"), Text("Schema", super::Generation_Schema)],
	));

	for (Order, Value) in super::Owners().iter().enumerate() {
		Out.push(Row(
			&format!("Owner/{}", Value.Name),
			vec![
				Text("Kind", "Owner"),
				Unsigned("Order", Order + 1),
				Text("Name", Value.Name),
				Text("Root", Value.Root),
				List("Provides", Value.Provides),
			],
		));
	}

	for (Order, Value) in super::Generators().iter().enumerate() {
		Out.push(Row(
			&format!("Generator/{}", Value.ID),
			vec![
				Text("Kind", "Generator"),
				Unsigned("Order", Order + 1),
				Text("ID", Value.ID),
				Text("Owner", Value.Owner),
				Text("Producer", Value.Producer),
				Text("Source", Value.Source),
				Text("Version", Value.Version),
				Text("Schema", Value.Schema),
				Text("Certificate", Value.Certificate),
				Text("CertificatePolicy", Value.Certificate_Policy),
				Text("Regen", Value.Regen),
				Text("Policy", Value.Policy),
				Text("Status", Value.Status),
				Text("Model", Value.Model),
				List("Inputs", Value.Inputs),
				List("Outputs", Value.Outputs),
				Text("Renderer", Value.Renderer),
				Text("Effect", Value.Effect),
				Text("Gate", Value.Gate),
			],
		));
	}

	let mut Artifacts:Vec<(u8, &super::Ledger_Row)> = Vec::new();

	for Each in super::Derivations() {
		if Each.Section == super::Section::Artifacts {
			if let Some(Order) = Each.Artifact_Order {
				Artifacts.push((Order, &Each.Ledger));
			}
		}
	}

	for Each in super::Other_Artifacts() {
		Artifacts.push((Each.Order, &Each.Ledger));
	}

	Artifacts.sort_by_key(|(Order, _)| *Order);

	for (Order, (_, Value)) in Artifacts.iter().enumerate() {
		Out.push(Row(
			&format!("Artifact/{}", Value.ID),
			vec![
				Text("Kind", "Artifact"),
				Unsigned("Order", Order + 1),
				Text("ID", Value.ID),
				Text("Domain", Value.Domain),
				Text("Producer", Value.Producer),
				Text("Source", Value.Source),
				Text("Version", Value.Version),
				Text("Schema", Value.Schema),
				Text("Certificate", Value.Certificate),
				Text("CertificatePolicy", Value.Certificate_Policy),
				Text("Regen", Value.Regen),
				Text("Policy", Value.Policy),
				Text("Gate", Value.Gate),
				List("Inputs", Value.Inputs),
				List("Outputs", Value.Outputs),
			],
		));
	}

	for (Order, Value) in super::Findings().iter().enumerate() {
		Out.push(Row(
			&format!("Finding/{}", Value.ID),
			vec![
				Text("Kind", "Finding"),
				Unsigned("Order", Order + 1),
				Text("ID", Value.ID),
				Text("Detail", Value.Detail),
				Text("Mode", Value.Mode),
				List("Writers", Value.Writers),
			],
		));
	}

	for (Order, Value) in super::Overlaps().iter().enumerate() {
		Out.push(Row(
			&format!("Overlap/{Value}"),
			vec![
				Text("Kind", "Overlap"),
				Unsigned("Order", Order + 1),
				Text("Path", Value),
			],
		));
	}

	for (Order, Value) in super::Splice_Allow().iter().enumerate() {
		Out.push(Row(
			&format!("SpliceAllow/{Value}"),
			vec![
				Text("Kind", "SpliceAllow"),
				Unsigned("Order", Order + 1),
				Text("Path", Value),
			],
		));
	}

	Out
}

/// Rebuild the generation-ledger view from published rows.
pub fn From_Rows(Rows:&[Store::Derived::Row::Type]) -> super::Ledger::Struct {
	let mut Out = super::Ledger::Struct::default();

	let mut Generators:Vec<(usize, super::Ledger::Row::Struct)> = Vec::new();

	let mut Artifacts:Vec<(usize, super::Ledger::Artifact::Struct)> =
		Vec::new();

	for Each in Rows {
		match Column_Text(Each, "Kind").as_str() {
			"Header" => Out.Schema = Column_Text(Each, "Schema"),

			"Owner" => {
				Out.Owners.push(super::Ledger::Owner::Struct {
					Name:Column_Text(Each, "Name"),

					Root:Column_Text(Each, "Root"),

					Provides:Column_List(Each, "Provides"),
				})
			},

			"Generator" => {
				Generators.push((
					Column_Unsigned(Each, "Order"),
					super::Ledger::Row::Struct {
						ID:Column_Text(Each, "ID"),

						Owner:Column_Text(Each, "Owner"),

						Producer:Column_Text(Each, "Producer"),

						Source:Column_Text(Each, "Source"),

						Version:Column_Text(Each, "Version"),

						Schema:Column_Text(Each, "Schema"),

						Certificate:Column_Text(Each, "Certificate"),

						Regen:Column_Text(Each, "Regen"),

						Policy:Column_Text(Each, "Policy"),

						CertificatePolicy:Column_Text(
							Each,
							"CertificatePolicy",
						),

						Status:Column_Text(Each, "Status"),

						Model:Column_Text(Each, "Model"),

						Inputs:Column_List(Each, "Inputs"),

						Outputs:Column_List(Each, "Outputs"),

						Renderer:Column_Text(Each, "Renderer"),

						Effect:Column_Text(Each, "Effect"),

						Gate:Column_Text(Each, "Gate"),
					},
				))
			},

			"Artifact" => {
				Artifacts.push((
					Column_Unsigned(Each, "Order"),
					super::Ledger::Artifact::Struct {
						ID:Column_Text(Each, "ID"),

						Domain:Column_Text(Each, "Domain"),

						Producer:Column_Text(Each, "Producer"),

						Source:Column_Text(Each, "Source"),

						Version:Column_Text(Each, "Version"),

						Schema:Column_Text(Each, "Schema"),

						Certificate:Column_Text(Each, "Certificate"),

						Inputs:Column_List(Each, "Inputs"),

						Outputs:Column_List(Each, "Outputs"),

						Regen:Column_Text(Each, "Regen"),

						Policy:Column_Text(Each, "Policy"),

						CertificatePolicy:Column_Text(
							Each,
							"CertificatePolicy",
						),

						Gate:Column_Text(Each, "Gate"),
					},
				))
			},

			"Finding" => {
				Out.Findings.push(super::Ledger::Finding::Struct {
					ID:Column_Text(Each, "ID"),

					Mode:Column_Text(Each, "Mode"),

					Detail:Column_Text(Each, "Detail"),

					Writers:Column_List(Each, "Writers"),
				})
			},

			"Overlap" => Out.Overlaps.push(Column_Text(Each, "Path")),

			"SpliceAllow" => Out.SpliceAllow.push(Column_Text(Each, "Path")),

			_ => {},
		}
	}

	Generators.sort_by_key(|(Order, _)| *Order);

	Artifacts.sort_by_key(|(Order, _)| *Order);

	Out.Generators = Generators.into_iter().map(|(_, Value)| Value).collect();

	Out.Artifacts = Artifacts.into_iter().map(|(_, Value)| Value).collect();

	Out
}

/// Publish the typed registry rows to `Target/Knowledge.redb`; answer whether
/// they changed.
pub fn Publish(Root:&Path) -> Result<bool, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let New = Rows();

	let Previous = match Store_Path.is_file() {
		true => {
			Store::Derived::Read::Fn(
				&Store_Path,
				Store::Derived::Kind::Enum::GenerationRegistry,
			)
			.ok()
		},

		false => None,
	};

	let Changed = Previous.as_deref() != Some(New.as_slice());

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",
				Parent.display()
			)
		})?;
	}

	Store::Derived::Publish::Fn(&Store_Path, &New)?;

	Ok(Changed)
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

fn List(Name:&str, Values:&[&'static str]) -> Store::Derived::Column::Type {
	Column(
		Name,
		Store::Derived::Value::Enum::TextList(
			Values.iter().map(|Each| (*Each).to_string()).collect(),
		),
	)
}

fn Row(
	Key:&str,

	Values:Vec<Store::Derived::Column::Type>,
) -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::GenerationRegistry,

		Key:Key.to_string(),

		Values,

		Provenance:String::from("Maintain.Registry@Land.Generation/1"),

		Source_Digest:String::new(),
	}
}

fn Column_Text(Row:&Store::Derived::Row::Type, Name:&str) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Column_Unsigned(Row:&Store::Derived::Row::Type, Name:&str) -> usize {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::Unsigned(Number) => {
					Some(*Number as usize)
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Column_List(Row:&Store::Derived::Row::Type, Name:&str) -> Vec<String> {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::TextList(Items) => {
					Some(Items.clone())
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

use std::path::Path;
