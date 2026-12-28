//! # Ownership::Render: deterministic typed Rust/TS and TOML projections of the ownership map
//!
//! ## Contract
//!
//! - `Rust(&Map)`: typed Rust projection with `Producer`, `Artifact` and
//!   `Finding` structs plus `Producers`, `Artifacts` and `Findings` static
//!   slices.
//! - `TypeScript(&Map)`: typed TypeScript interfaces and const arrays.
//! - `TOML(&Map)`: human-readable map artifact (`[[Producers]]`,
//!   `[[Artifacts]]`, `[[Findings]]`).
//! - Every projection starts with the shared `Hosted::Provenance::Emit` banner
//!   and is deterministic for a given map.
//!
//! ## Limits
//!
//! - Projections are generated code/text, never parsed back for build
//!   decisions; the gate derives from declarations and facts.

/// Render the typed Rust projection.
pub fn Rust(Map:&super::Model::Map) -> Result<String, String> {

	let Banner = super::Contract::Generator;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		Banner,

		super::Contract::Domain_Version,

		super::Contract::Domain_ID,

		super::Contract::Regen_Command,
	);

	let mut Out = String::new();

	Out.push_str(&Generator.Banner(false));

	if !Out.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(
		"//! # Ownership: generated artifact ownership map\n\
		 //!\n\
		 //! Projected from the generation ledger and filesystem facts by \
		 `Maintain Ownership`; do not edit by hand.\n\n",
	);

	Out.push_str("/// One generator or derivation producer row.\n");

	Out.push_str(
		"pub struct Producer {\n\
		 \tpub ID:&'static str,\n\
		 \tpub Kind:&'static str,\n\
		 \tpub Owner:&'static str,\n\
		 \tpub Crate:&'static str,\n\
		 \tpub Producer:&'static str,\n\
		 \tpub Source:&'static str,\n\
		 \tpub Version:&'static str,\n\
		 \tpub Schema:&'static str,\n\
		 \tpub Certificate:&'static str,\n\
		 \tpub Gate:&'static str,\n\
		 \tpub Regen:&'static str,\n\
		 \tpub Policy:&'static str,\n\
		 \tpub Inputs:&'static [&'static str],\n\
		 \tpub Outputs:&'static [&'static str],\n\
		 }\n\n",
	);

	Out.push_str("/// One artifact ownership row.\n");

	Out.push_str(
		"pub struct Artifact {\n\
		 \tpub Path:&'static str,\n\
		 \tpub Kind:&'static str,\n\
		 \tpub Owner:&'static str,\n\
		 \tpub Crate:&'static str,\n\
		 \tpub Host:&'static str,\n\
		 \tpub Producer:&'static str,\n\
		 \tpub Consumers:&'static [&'static str],\n\
		 \tpub Storage:&'static str,\n\
		 \tpub Format:&'static str,\n\
		 \tpub Freshness:&'static str,\n\
		 \tpub Certificate:&'static str,\n\
		 \tpub Gate:&'static str,\n\
		 \tpub Declared:bool,\n\
		 \tpub Exists:bool,\n\
		 }\n\n",
	);

	Out.push_str("/// One ownership gate finding.\n");

	Out.push_str(
		"pub struct Finding {\n\
		 \tpub Kind:&'static str,\n\
		 \tpub Path:&'static str,\n\
		 \tpub Producer:&'static str,\n\
		 \tpub Consumer:&'static str,\n\
		 \tpub Detail:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(&format!(
		"/// Ownership map schema tag.\npub const Schema:&str = {};\n\n",

		Rust_Quote(&Map.Schema)?
	));

	Out.push_str(&format!(
		"/// Producer that wrote this map.\npub const Generator:&str = {};\n\n",

		Rust_Quote(&Map.Generator)?
	));

	Out.push_str("/// Every producer row, sorted by id.\n");

	Out.push_str("pub static Producers:&[Producer] = &[\n");

	for Producer in &Map.Producers {
		Out.push_str("\tProducer {\n");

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
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str(&format!(
			"\t\tInputs:&{},\n",

			Rust_Array(&Producer.Inputs)?
		));

		Out.push_str(&format!(
			"\t\tOutputs:&{},\n",

			Rust_Array(&Producer.Outputs)?
		));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("/// Every artifact row, sorted by path.\n");

	Out.push_str("pub static Artifacts:&[Artifact] = &[\n");

	for Row in &Map.Artifacts {
		Out.push_str("\tArtifact {\n");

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
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str(&format!(
			"\t\tConsumers:&{},\n",

			Rust_Array(&Row.Consumers)?
		));

		Out.push_str(&format!("\t\tDeclared:{},\n", Row.Declared));

		Out.push_str(&format!("\t\tExists:{},\n", Row.Exists));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("/// Every ownership finding, sorted deterministically.\n");

	Out.push_str("pub static Findings:&[Finding] = &[\n");

	for Finding in &Map.Findings {
		Out.push_str("\tFinding {\n");

		for (Name, Value) in [
			("Kind", Finding.Kind.as_str()),

			("Path", Finding.Path.as_str()),

			("Producer", Finding.Producer.as_str()),

			("Consumer", Finding.Consumer.as_str()),

			("Detail", Finding.Detail.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n");

	Ok(Out)
}

/// Render the typed TypeScript projection.
pub fn TypeScript(Map:&super::Model::Map) -> Result<String, String> {

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Contract::Generator,

		super::Contract::Domain_Version,

		super::Contract::Domain_ID,

		super::Contract::Regen_Command,
	);

	let mut Out = String::new();

	Out.push_str(&Generator.Banner(false));

	if !Out.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(
		"// Typed ownership map projected from the generation ledger and \
		 filesystem facts.\n\n",
	);

	Out.push_str(&format!(
		"export const OwnershipSchema = {} as const;\n\n",

		JSON_Quote(&Map.Schema)?
	));

	Out.push_str(
		"export interface OwnershipProducer {\n\
		 \treadonly ID: string;\n\
		 \treadonly Kind: string;\n\
		 \treadonly Owner: string;\n\
		 \treadonly Crate: string;\n\
		 \treadonly Producer: string;\n\
		 \treadonly Source: string;\n\
		 \treadonly Version: string;\n\
		 \treadonly Schema: string;\n\
		 \treadonly Certificate: string;\n\
		 \treadonly Gate: string;\n\
		 \treadonly Regen: string;\n\
		 \treadonly Policy: string;\n\
		 \treadonly Inputs: readonly string[];\n\
		 \treadonly Outputs: readonly string[];\n\
		 }\n\n",
	);

	Out.push_str(
		"export interface OwnershipArtifact {\n\
		 \treadonly Path: string;\n\
		 \treadonly Kind: string;\n\
		 \treadonly Owner: string;\n\
		 \treadonly Crate: string;\n\
		 \treadonly Host: string;\n\
		 \treadonly Producer: string;\n\
		 \treadonly Consumers: readonly string[];\n\
		 \treadonly Storage: string;\n\
		 \treadonly Format: string;\n\
		 \treadonly Freshness: string;\n\
		 \treadonly Certificate: string;\n\
		 \treadonly Gate: string;\n\
		 \treadonly Declared: boolean;\n\
		 \treadonly Exists: boolean;\n\
		 }\n\n",
	);

	Out.push_str(
		"export interface OwnershipFinding {\n\
		 \treadonly Kind: string;\n\
		 \treadonly Path: string;\n\
		 \treadonly Producer: string;\n\
		 \treadonly Consumer: string;\n\
		 \treadonly Detail: string;\n\
		 }\n\n",
	);

	Out.push_str(
		"export const OwnershipProducers: readonly OwnershipProducer[] = [\n",
	);

	for Producer in &Map.Producers {
		Out.push_str("\t{\n");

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
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!(
			"\t\tInputs: {},\n",

			JSON_Array(&Producer.Inputs)?
		));

		Out.push_str(&format!(
			"\t\tOutputs: {},\n",

			JSON_Array(&Producer.Outputs)?
		));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const OwnershipArtifacts: readonly OwnershipArtifact[] = [\n",
	);

	for Row in &Map.Artifacts {
		Out.push_str("\t{\n");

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
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!(
			"\t\tConsumers: {},\n",

			JSON_Array(&Row.Consumers)?
		));

		Out.push_str(&format!("\t\tDeclared: {},\n", Row.Declared));

		Out.push_str(&format!("\t\tExists: {},\n", Row.Exists));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const OwnershipFindings: readonly OwnershipFinding[] = [\n",
	);

	for Finding in &Map.Findings {
		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Kind", Finding.Kind.as_str()),

			("Path", Finding.Path.as_str()),

			("Producer", Finding.Producer.as_str()),

			("Consumer", Finding.Consumer.as_str()),

			("Detail", Finding.Detail.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n");

	Ok(Out)
}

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

	Out.push_str(&format!(
		"Schema = {}\nGenerator = {}\n\n",

		JSON_Quote(&Map.Schema)?,

		JSON_Quote(&Map.Generator)?
	));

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
			Out.push_str(&format!("{Name} = {}\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!(
			"Inputs = {}\nOutputs = {}\n\n",

			JSON_Array(&Producer.Inputs)?,

			JSON_Array(&Producer.Outputs)?
		));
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
			Out.push_str(&format!("{Name} = {}\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!(
			"Consumers = {}\nDeclared = {}\nExists = {}\n\n",

			JSON_Array(&Row.Consumers)?,

			Row.Declared,

			Row.Exists
		));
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
			Out.push_str(&format!("{Name} = {}\n", JSON_Quote(Value)?));
		}

		Out.push('\n');
	}

	Ok(Out)
}

fn Rust_Quote(Text:&str) -> Result<String, String> { Ok(format!("{Text:?}")) }

fn Rust_Array(Items:&[String]) -> Result<String, String> {

	let mut Parts:Vec<String> = Vec::new();

	for Each in Items {
		Parts.push(Rust_Quote(Each)?);
	}

	Ok(format!("[{}]", Parts.join(", ")))
}

fn JSON_Quote(Text:&str) -> Result<String, String> {

	serde_json::to_string(Text)
		.map_err(|Why| format!("ownership render: {Why}"))
}

fn JSON_Array(Items:&[String]) -> Result<String, String> {

	let mut Parts:Vec<String> = Vec::new();

	for Each in Items {
		Parts.push(JSON_Quote(Each)?);
	}

	Ok(format!("[{}]", Parts.join(", ")))
}
