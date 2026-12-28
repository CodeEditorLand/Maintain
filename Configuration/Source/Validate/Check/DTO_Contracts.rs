//! # Validate::Check::DTO_Contracts: DTO manifest structure and freshness
//!
//! ## Contract
//!
//! - Validates the two authored DTO manifests without a build:
//!   - `Element/Common/Configuration/DTO.json`: Schema 1, unique family names,
//!     every family Source exists, Structs is a non-empty list, every Output
//!     (Sky `.d.ts`, Mountain `.rs`) exists, is named after the family and is
//!     produced by exactly one family.
//!   - `Element/Mountain/Configuration/DTO.json`: Schema 1; every Mapped,
//!     Pending and Allow row names an existing source file, a valid Struct kind
//!     (`Struct`/`Enum`), non-empty Common/Family/Missing/Owner/Reason fields;
//!     paths are unique within a section and disjoint across sections; Mapped
//!     Mode is `Adapt` or `Alias`.
//! - `MUST` collect every problem in a manifest and report all of them
//!   (Mountain caps at 60 rows plus a bounded sample).
//! - Derives the canonical Common DTO project from the Rust sources
//!   (`Derive::DTO::Derive::Surface::Fn`) and checks every struct field and
//!   enum variant for an empty wire name, a duplicate wire name (serde casing
//!   or rename collision), a redundant alias, and an alias that collides with
//!   another field's canonical name or alias. It then derives
//!   `Derivation::DTO::Domain` and hands one shared
//!   `Hosted::Derivation::Drift::Declaration` over `Domain::Artifacts`, the
//!   derivation findings and the fresh certificate to the drift engine, so
//!   every generated Sky declaration, cross-language module and the checked-in
//!   certificate must equal a fresh derivation from source.
//! - `MUST NOT` write or regenerate anything; generator parity remains with
//!   Maintain's `DTOManifest` / `GenerationRegistry` gates and `DTOParity`, and
//!   stale outputs report the exact `Maintain Codegen DTO` command.
//!
//! ## Limits
//!
//! - Does not regenerate outputs; freshness is reported as an error row.
//! - Type shapes are compared through the rendered bytes of the canonical
//!   domain, not through an independent TypeScript AST walk.
//! - Messages render missing JSON values as `undefined`, matching the
//!   JavaScript validator's template interpolation.

use crate::Validate::{
	Options,
	Report,
	Repository::{Is_File, Read_JSON, Sample},
};

const Struct_Kinds:&[&str] = &["Enum", "Struct"];

const Modes:&[&str] = &["Adapt", "Alias"];

fn Non_Empty(Value:Option<&serde_json::Value>) -> Option<String> {

	let Text = Value?.as_str()?;

	match Text.trim().is_empty() {
		true => None,

		false => Some(Text.to_string()),
	}
}

fn Show(Value:Option<&serde_json::Value>) -> String {

	match Value {
		Some(serde_json::Value::String(Text)) => Text.clone(),

		Some(Value) => Value.to_string(),

		None => String::from("undefined"),
	}
}

fn Schema_Problem(Manifest:&serde_json::Value, Problems:&mut Vec<String>) {

	let Schema = Manifest.get("Schema");

	if Schema.and_then(serde_json::Value::as_i64) != Some(1) {
		Problems.push(format!("Schema must be 1, found {}", Show(Schema)));
	}
}

/// Check one item's canonical wire names and deserialisation aliases.
fn Check_Names(
	Where:&str,

	Entries:&[(String, String, Vec<String>)],

	Problems:&mut Vec<String>,
) {

	let mut Canonical:std::collections::BTreeMap<String, String> =
		std::collections::BTreeMap::new();

	for (Rust, Wire, _) in Entries {
		if Wire.is_empty() {
			Problems.push(format!("{Where}.{Rust}: wire name is empty"));

			continue;
		}

		if let Some(Other) = Canonical.insert(Wire.clone(), Rust.clone()) {
			Problems.push(format!(
				"{Where}: wire name `{Wire}` collides between `{Other}` and `{Rust}`"
			));
		}
	}

	let mut Aliases:std::collections::BTreeMap<String, String> =
		std::collections::BTreeMap::new();

	for (Rust, Wire, List) in Entries {
		for Alias in List {
			if Alias.is_empty() {
				Problems.push(format!("{Where}.{Rust}: alias is empty"));

				continue;
			}

			if Alias == Wire {
				Problems.push(format!(
					"{Where}.{Rust}: alias `{Alias}` repeats the canonical wire name"
				));
			}

			if let Some(Other) = Canonical.get(Alias) {
				if Other != Rust {
					Problems.push(format!(
						"{Where}: alias `{Alias}` on `{Rust}` collides with the wire name of `{Other}`"
					));
				}
			}

			if let Some(Other) = Aliases.insert(Alias.clone(), Rust.clone()) {
				if Other != *Rust {
					Problems.push(format!(
						"{Where}: alias `{Alias}` is claimed by both `{Other}` and `{Rust}`"
					));
				}
			}
		}
	}
}

/// Run the DTO manifest checks; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("dto-contracts");

	// ---- 1. Common manifest -------------------------------------------------

	let Common_Path = Root.join("Element/Common/Configuration/DTO.json");

	let Common = match Read_JSON(&Common_Path) {
		Ok(Value) => Ok(Value),

		Err(Error) => {
			Err(match Is_File(&Common_Path) {
				true => Error,

				false => String::from("missing"),
			})
		},
	};

	match Common {
		Err(Error) => {
			Report.Error("parse Element/Common/Configuration/DTO.json", &Error)
		},

		Ok(Manifest) => {
			let mut Problems:Vec<String> = Vec::new();

			Schema_Problem(&Manifest, &mut Problems);

			match Manifest.get("Families").and_then(serde_json::Value::as_array)

			{
				None => {
					Problems.push(String::from("Families must be an array"))
				},

				Some(Families) => {
					let mut Seen_Names:std::collections::BTreeSet<String> =
						std::collections::BTreeSet::new();

					let mut Seen_Outputs:std::collections::BTreeMap<
						String,

						String,

					> = std::collections::BTreeMap::new();

					let mut Output_Count:usize = 0;

					for (Index, Family) in Families.iter().enumerate() {
						let Name_Value = Family.get("Name");

						let Name = Non_Empty(Name_Value);

						let Where = match &Name {
							Some(Name) => format!("Families[{Index}] ({Name})"),

							None => format!("Families[{Index}]"),
						};

						let Some(Name) = Name else {
							Problems.push(format!(
								"{Where}: Name must be a non-empty string"
							));

							continue;
						};

						if !Seen_Names.insert(Name.clone()) {
							Problems.push(format!(
								"{Where}: duplicate family name"
							));
						}

						let Source = Non_Empty(Family.get("Source"));

						let Source_Exists = match &Source {
							Some(Source) => Is_File(&Root.join(Source)),

							None => false,
						};

						if !Source_Exists {
							Problems.push(format!(
								"{Where}: Source '{}' does not exist",

								Source.unwrap_or_else(|| {
									Show(Family.get("Source"))
								})
							));
						}

						let Structs_Ok = match Family
							.get("Structs")
							.and_then(serde_json::Value::as_array)

						{
							Some(Structs) => {
								!Structs.is_empty()

									&& Structs.iter().all(|Each| {
										Non_Empty(Some(Each)).is_some()
									})
							},

							None => false,
						};

						if !Structs_Ok {
							Problems.push(format!(
								"{Where}: Structs must be a non-empty array of names"
							));
						}

						let Some(Outputs) = Family
							.get("Outputs")
							.and_then(serde_json::Value::as_object)

						else {
							Problems.push(format!(
								"{Where}: Outputs must be an object"
							));

							continue;
						};

						for (Target, Path_Value) in Outputs {
							Output_Count += 1;

							if Target != "Sky" && Target != "Mountain" {
								Problems.push(format!(
									"{Where}: unknown Outputs key '{Target}' (expected Sky or Mountain)"
								));
							}

							let Some(Path) = Non_Empty(Some(Path_Value)) else {
								Problems.push(format!(
									"{Where}: Outputs.{Target} must be a non-empty path"
								));

								continue;
							};

							if !Is_File(&Root.join(&Path)) {
								Problems.push(format!(
									"{Where}: generated output {Path} is missing"
								));

								continue;
							}

							let Base = Path.rsplit('/').next().unwrap_or("");

							if Base != format!("{Name}.d.ts")

								&& Base != format!("{Name}.rs")

							{
								Problems.push(format!(
									"{Where}: output {Path} is not named after family '{Name}'"
								));
							}

							if let Some(Owner) = Seen_Outputs.get(&Path) {
								Problems.push(format!(
									"{Where}: output {Path} is also produced by family '{Owner}'"
								));
							}

							Seen_Outputs.insert(Path, Name.clone());
						}
					}

					Report.Info(
						"Common DTO inventory",

						&format!(
							"{} families, {Output_Count} generated outputs",

							Families.len()
						),
					);
				},
			}

			if Problems.is_empty() {
				Report.Pass(
					"Element/Common/Configuration/DTO.json is structurally valid and every generated output exists",

					"",
				);
			} else {
				for Problem in &Problems {
					Report.Error("Common DTO manifest", Problem);
				}
			}
		},
	}

	// ---- 2. Mountain manifest ----------------------------------------------

	let Mountain_Path = Root.join("Element/Mountain/Configuration/DTO.json");

	let Mountain = match Read_JSON(&Mountain_Path) {
		Ok(Value) => Ok(Value),

		Err(Error) => {
			Err(match Is_File(&Mountain_Path) {
				true => Error,

				false => String::from("missing"),
			})
		},
	};

	match Mountain {
		Err(Error) => {
			Report
				.Error("parse Element/Mountain/Configuration/DTO.json", &Error)
		},

		Ok(Manifest) => {
			let mut Problems:Vec<String> = Vec::new();

			Schema_Problem(&Manifest, &mut Problems);

			let Sections:&[(&str, &[&str])] = &[
				("Mapped", &["Common", "Mode"]),

				("Pending", &["Family", "Missing", "Owner"]),

				("Allow", &["Reason"]),
			];

			let mut Path_Owners:std::collections::BTreeMap<String, &str> =
				std::collections::BTreeMap::new();

			for (Section, Extra_Fields) in Sections {
				let Some(Rows) = Manifest
					.get(*Section)
					.and_then(serde_json::Value::as_array)

				else {
					Problems.push(format!("{Section} must be an array"));

					continue;
				};

				let mut Seen:std::collections::BTreeSet<String> =
					std::collections::BTreeSet::new();

				for (Index, Row) in Rows.iter().enumerate() {
					let Path_Value = Row.get("Path");

					let Path = Non_Empty(Path_Value);

					let Where = match &Path {
						Some(Path) => format!("{Section}[{Index}] ({Path})"),

						None => format!("{Section}[{Index}]"),
					};

					let Some(Path) = Path else {
						Problems.push(format!(
							"{Where}: Path must be a non-empty string"
						));

						continue;
					};

					if !Is_File(&Root.join(&Path)) {
						Problems.push(format!(
							"{Where}: source file does not exist"
						));
					}

					let Struct_Value = Row.get("Struct");

					let Struct_Ok = Struct_Value
						.and_then(serde_json::Value::as_str)
						.is_some_and(|Kind| Struct_Kinds.contains(&Kind));

					if !Struct_Ok {
						Problems.push(format!(
							"{Where}: Struct '{}' must be Struct or Enum",

							Show(Struct_Value)
						));
					}

					for Field in *Extra_Fields {
						if Non_Empty(Row.get(*Field)).is_none() {
							Problems.push(format!(
								"{Where}: {Field} must be a non-empty string"
							));
						}
					}

					if *Section == "Mapped" {
						let Mode_Value = Row.get("Mode");

						let Mode_Ok = Mode_Value
							.and_then(serde_json::Value::as_str)
							.is_some_and(|Mode| Modes.contains(&Mode));

						if !Mode_Ok {
							Problems.push(format!(
								"{Where}: Mode '{}' must be Adapt or Alias",

								Show(Mode_Value)
							));
						}
					}

					if !Seen.insert(Path.clone()) {
						Problems.push(format!(
							"{Where}: duplicate path in {Section}"
						));
					}

					if let Some(Owner) = Path_Owners.get(&Path) {
						Problems.push(format!(
							"{Where}: path already listed in {Owner}"
						));
					} else {
						Path_Owners.insert(Path, *Section);
					}
				}

				Report.Info(
					&format!("{Section} rows"),

					&format!("{} checked", Rows.len()),
				);
			}

			if Problems.is_empty() {
				Report.Pass(
					"Element/Mountain/Configuration/DTO.json sections are valid, disjoint and every source path exists",

					"",
				);
			} else {
				for Problem in Problems.iter().take(60) {
					Report.Error("Mountain DTO manifest", Problem);
				}

				if Problems.len() > 60 {
					Report.Error(
						"Mountain DTO manifest",

						&format!(
							"… +{} more: {}",

							Problems.len() - 60,

							Sample(&Problems[60..], 8)
						),
					);
				}
			}
		},
	}

	// ---- 3. Canonical Rust DTO contract and generated freshness ------------

	match crate::Derive::DTO::Derive::Surface::Fn::Fn(&Root) {
		Err(Error) => {
			Report.Error("derive Common DTO contract", &Error);
		},

		Ok(Project) => {
			let mut Problems:Vec<String> = Vec::new();

			let mut Fields:usize = 0;

			let mut Variants:usize = 0;

			for Family in &Project.Families {
				for Item in &Family.Items {
					let Where = format!("{}.{}", Family.Name, Item.Name);

					match Item.Kind {
						crate::Derive::DTO::Model::Item_Kind::Enum::Struct => {
							Fields += Item.Fields.len();

							let Entries:Vec<(String, String, Vec<String>)> =
								Item.Fields
									.iter()
									.map(|Field| {
										if Field.Optional && Field.Nullable {
											Problems.push(format!(
												"{Where}.{}: optional and nullable are both set",

												Field.Wire_Name
											));
										}

										(
											Field.Rust_Name.clone(),

											Field.Wire_Name.clone(),

											Field.Aliases.clone(),
										)
									})
									.collect();

							Check_Names(&Where, &Entries, &mut Problems);
						},

						crate::Derive::DTO::Model::Item_Kind::Enum::Enum => {
							Variants += Item.Variants.len();

							let Entries:Vec<(String, String, Vec<String>)> =
								Item.Variants
									.iter()
									.map(|Variant| {
										(
											Variant.Rust_Name.clone(),

											Variant.Wire_Name.clone(),

											Variant.Aliases.clone(),
										)
									})
									.collect();

							Check_Names(&Where, &Entries, &mut Problems);
						},
					}
				}
			}

			Report.Info(
				"Common DTO contract",

				&format!(
					"{} families, {Fields} struct fields, {Variants} enum variants",

					Project.Families.len()
				),
			);

			if Problems.is_empty() {
				Report.Pass(
					"Common DTO wire names and serde aliases are unique and well-formed",

					"",
				);
			} else {
				for Problem in Problems.iter().take(60) {
					Report.Error("Common DTO contract", Problem);
				}

				if Problems.len() > 60 {
					Report.Error(
						"Common DTO contract",

						&format!(
							"… +{} more: {}",

							Problems.len() - 60,

							Sample(&Problems[60..], 8)
						),
					);
				}
			}

			let Input = crate::Derivation::DTO::Input::New(Root.clone());

			match Hosted::Derivation::Machine::New()
				.Derive::<crate::Derivation::DTO::Domain>(&Input)

			{
				Err(Why) => {
					Report.Error(
						"check generated DTO freshness",

						&Why.to_string(),
					);
				},

				Ok(Outcome) => {
					let Generator =
						crate::Derivation::DTO::Provenance_Generator();

					let Declaration =
						Hosted::Derivation::Drift::Declaration::New(
							&Root, &Generator,
						)
						.With_Label("dto artifact")
						.With_Outputs(
							<crate::Derivation::DTO::Domain as Hosted::Derivation::Domain>::Artifacts(
								&Input,

								&Outcome.Value,
							),
						)
						.With_Scopes(&[
							"Element/Sky/Source/Generated/DTO",

							"Element/Common/TypeScript/Generated/Contract",

							"Element/Common/Configuration/Source/Generated/Contract",
						])
						.With_Findings(&Outcome.Findings)
						.With_Certificate(
							crate::Derivation::DTO::Certificate_Path,
						)
						.With_Fresh_Certificate(Outcome.Certificate.clone());

					let Findings =
						Hosted::Derivation::Drift::Verify(&Declaration)
							.Findings;

					if Findings.is_empty() {
						Report.Pass(
							"Generated Sky DTO declarations, Mountain aliases and certificate match the canonical Rust DTO contract",

							"",
						);
					} else {
						for Finding in Findings {
							Report.Error(
								"Generated DTO output is stale or missing",

								&Finding.Detail,
							);
						}
					}
				},
			}
		},
	}

	Report
}
