//! # Ownership::Render: deterministic TOML projection of the ownership map
//!
//! ## Contract
//!
//! - `TOML(&Map)`: human-readable map artifact (`[[Producers]]`,
//!   `[[Artifacts]]`, `[[Findings]]`).
//! - The projection starts with the shared `Hosted::Provenance::Emit` banner
//!   and is deterministic for a given map.
//!
//! ## Limits
//!
//! - The projection is generated text, never parsed back for build decisions;
//!   the gate derives from declarations and facts.

/// Render the human-readable TOML map artifact.
pub fn TOML(Map:&super::Model::Map) -> Result<String, String> {

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Contract::Generator,

		super::Contract::Domain_Version,

		super::Contract::Domain_ID,

		super::Contract::Regen_Command,
	);

	let mut Out = String::new();

	Out.push_str(&Generator.Hash_Banner());

	if !Out.ends_with('\n') {
		Out.push('\n');
	}

	let _ = write!(
		Out,

		"Schema = {}\nGenerator = {}\n\n",

		JSON_Quote(&Map.Schema)?,

		JSON_Quote(&Map.Generator)?
	);

	for Producer in &Map.Producers {
		Out.push_str("[[Producers]]\n");

		for (Name, Value) in [
			("ID", Producer.ID.as_str()),

			("Kind", Producer.Kind.as_str()),

			("Owner", Producer.Owner.as_str()),

			("Crate", Producer.Crate.as_str()),

			("Producer", Producer.Producer.as_str()),

			("Source", Producer.Source.as_str()),

			("Version", Producer.Version.as_str()),

			("Schema", Producer.Schema.as_str()),

			("Certificate", Producer.Certificate.as_str()),

			("Gate", Producer.Gate.as_str()),

			("Regen", Producer.Regen.as_str()),

			("Policy", Producer.Policy.as_str()),
		] {
			let _ = write!(Out, "{Name} = {}\n", JSON_Quote(Value)?);
		}

		let _ = write!(
			Out,

			"Inputs = {}\nOutputs = {}\n\n",

			JSON_Array(&Producer.Inputs)?,

			JSON_Array(&Producer.Outputs)?
		);
	}

	for Row in &Map.Artifacts {
		Out.push_str("[[Artifacts]]\n");

		for (Name, Value) in [
			("Path", Row.Path.as_str()),

			("Kind", Row.Kind.as_str()),

			("Owner", Row.Owner.as_str()),

			("Crate", Row.Crate.as_str()),

			("Host", Row.Host.as_str()),

			("Producer", Row.Producer.as_str()),

			("Storage", Row.Storage.as_str()),

			("Format", Row.Format.as_str()),

			("Freshness", Row.Freshness.as_str()),

			("Certificate", Row.Certificate.as_str()),

			("Gate", Row.Gate.as_str()),
		] {
			let _ = write!(Out, "{Name} = {}\n", JSON_Quote(Value)?);
		}

		let _ = write!(
			Out,

			"Consumers = {}\nDeclared = {}\nExists = {}\n\n",

			JSON_Array(&Row.Consumers)?,

			Row.Declared,

			Row.Exists
		);
	}

	for Finding in &Map.Findings {
		Out.push_str("[[Findings]]\n");

		for (Name, Value) in [
			("Kind", Finding.Kind.as_str()),

			("Path", Finding.Path.as_str()),

			("Producer", Finding.Producer.as_str()),

			("Consumer", Finding.Consumer.as_str()),

			("Detail", Finding.Detail.as_str()),
		] {
			let _ = write!(Out, "{Name} = {}\n", JSON_Quote(Value)?);
		}

		Out.push('\n');
	}

	Ok(Out)
}

fn JSON_Quote(Text:&str) -> Result<String, String> {

	serde_json::to_string(Text)
		.map_err(|Why| format!("ownership render: {Why}"))
}

fn JSON_Array(Items:&[String]) -> Result<String, String> {

	let mut Out = String::from("[");

	for (Index, Each) in Items.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&JSON_Quote(Each)?);
	}

	Out.push(']');

	Ok(Out)
}

use std::fmt::Write as _;
