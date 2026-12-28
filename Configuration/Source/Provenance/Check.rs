//! # Provenance::Check: stale, drifted, missing and metadata findings with exact regeneration steps
//!
//! ## Contract
//!
//! - `Finding`: one named provenance problem: `ID`, `Kind`, `Path`, `Detail`
//!   and the exact `Regen` command for the owning row.
//! - `Fn(Root) -> Result<Vec<Finding>, String>`: validate every generator and
//!   artifact row's provenance columns, policy consistency, source and
//!   certificate; compare the recorded manifest entry set and metadata with the
//!   ledger; recompute every recorded input/output digest; check the producer
//!   banner of every checked-in code/Markdown output.
//! - Declared inputs are compared through `Digest::Clean`, the same
//!   canonicalizer `Digest::Input` uses when recording manifest paths, so a
//!   parenthetical ledger annotation such as `Target/Knowledge.redb (Editor
//!   plan)` stays metadata and matches the recorded `Target/Knowledge.redb` row
//!   instead of producing a missing/extra pair.
//! - `MUST` report every finding in deterministic `(ID, Kind, Path)` order and
//!   never stop at the first one.
//! - `MUST NOT` write; a missing manifest is the finding `MissingManifest`, not
//!   an error.
//!
//! ## Limits
//!
//! - Digest comparison proves drift since the manifest was written, not that a
//!   generator's semantic invariants hold; those stay with its own check.

use std::{collections::BTreeMap, path::Path};

/// One provenance finding with its exact regeneration step.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	/// Owning ledger row id, or `Manifest` for a manifest-level finding.
	pub ID:String,

	/// Finding kind (`StaleInput`, `DriftedOutput`, `MissingOutput`,
	/// `HeaderMismatch`, `MetadataDrift`, `MissingEntry`, `UnknownEntry`,
	/// `MissingManifest`, ...).
	pub Kind:String,

	/// Repository-relative path the finding names, or empty.
	pub Path:String,

	/// Human-readable detail with recorded and current values.
	pub Detail:String,

	/// Exact regeneration command for the owning row.
	pub Regen:String,
}

fn Finding(
	ID:&str,

	Kind:&str,

	Path:&str,

	Detail:String,

	Regen:&str,
) -> Finding {
	Finding {
		ID:ID.to_string(),

		Kind:Kind.to_string(),

		Path:Path.to_string(),

		Detail,

		Regen:Regen.to_string(),
	}
}

struct Spec {
	ID:String,

	Producer:String,

	Version:String,

	Schema:String,

	Certificate:String,

	Regen:String,

	Policy:String,

	Inputs:Vec<String>,

	Outputs:Vec<String>,
}

fn Show(SHA:&str) -> &str {
	match SHA.is_empty() {
		true => "-",

		false => SHA,
	}
}

fn Validate_Metadata(
	Root:&Path,

	Row:&Spec,

	Source:&str,

	Findings:&mut Vec<Finding>,
) {
	let Regen = match Row.Regen.is_empty() {
		true => super::Contract::Regen_Command,

		false => Row.Regen.as_str(),
	};

	for (Field, Value) in [
		("ID", &Row.ID),
		("Producer", &Row.Producer),
		("Version", &Row.Version),
		("Schema", &Row.Schema),
		("Regen", &Row.Regen),
		("Policy", &Row.Policy),
	] {
		if Value.is_empty() {
			Findings.push(Finding(
				&Row.ID,
				"MetadataMissing",
				"",
				format!("{Field} is empty"),
				Regen,
			));
		}
	}

	if !Row.Policy.is_empty() && !super::Contract::Policy_Allowed(&Row.Policy) {
		Findings.push(Finding(
			&Row.ID,
			"MetadataInvalid",
			"",
			format!(
				"Policy `{}` is not CheckedIn, BuildOnly, Mixed or \
				 DirectiveOnly",
				Row.Policy
			),
			Regen,
		));
	} else if !Row.Policy.is_empty() {
		let Expected = super::Contract::Expected_Policy(&Row.Outputs);

		if Expected != Row.Policy {
			Findings.push(Finding(
				&Row.ID,
				"MetadataInvalid",
				"",
				format!(
					"Policy `{}` does not match the declared outputs \
					 (expected `{Expected}`)",
					Row.Policy
				),
				Regen,
			));
		}
	}

	if !Source.is_empty() && !Root.join(Source).is_file() {
		Findings.push(Finding(
			&Row.ID,
			"MetadataInvalid",
			Source,
			format!("generator source `{Source}` is missing"),
			Regen,
		));
	}

	if Row.Inputs.is_empty() {
		Findings.push(Finding(
			&Row.ID,
			"MetadataMissing",
			"",
			String::from("no Inputs declared"),
			Regen,
		));
	}

	if !Row.Certificate.is_empty() {
		let At = Root.join(&Row.Certificate);

		match std::fs::read_to_string(&At) {
			Err(Why) => {
				Findings.push(Finding(
					&Row.ID,
					"CertificateMissing",
					&Row.Certificate,
					format!("certificate `{}`: {Why}", Row.Certificate),
					Regen,
				))
			},

			Ok(Text) => {
				match serde_json::from_str::<serde_json::Value>(&Text) {
					Err(Why) => {
						Findings.push(Finding(
							&Row.ID,
							"CertificateInvalid",
							&Row.Certificate,
							format!("certificate `{}`: {Why}", Row.Certificate),
							Regen,
						))
					},

					Ok(Value) => {
						let Canonical = Value
							.get("Schema")
							.and_then(serde_json::Value::as_str)
							== Some(Hosted::Certificate::Schema);

						if Canonical {
							match Hosted::Certificate::Parse(&Text) {
								Err(Why) => {
									Findings.push(Finding(
										&Row.ID,
										"CertificateInvalid",
										&Row.Certificate,
										format!(
											"certificate `{}`: {Why}",
											Row.Certificate
										),
										Regen,
									))
								},

								Ok(Cert) => {
									if !Cert.Generator.is_empty() {
										if let Some(Problem) =
											Hosted::Certificate::Check_Generator(
												&Cert,
												&Row.Producer,
											) {
											Findings.push(Finding(
												&Row.ID,
												"CertificateGenerator",
												&Row.Certificate,
												Problem.Detail,
												Regen,
											));
										}
									}

									for Problem in Hosted::Certificate::Verify(
										&Cert,
									)
									.into_iter()
									.chain(super::Digest::Fresh_Certificate(
										&Cert, Root,
									)) {
										let Problem_Regen =
											match Problem.Regen.is_empty() {
												true => Regen.to_string(),

												false => Problem.Regen,
											};

										Findings.push(Finding(
											&Row.ID,
											&Problem.Code,
											&Problem.Path,
											Problem.Detail,
											&Problem_Regen,
										));
									}
								},
							}
						} else {
							let Declared = Value
								.get("Schema")
								.or_else(|| Value.get("Version"))
								.and_then(serde_json::Value::as_str);

							if let Some(Declared) = Declared {
								if Declared != Row.Schema {
									Findings.push(Finding(
										&Row.ID,
										"CertificateSchema",
										&Row.Certificate,
										format!(
											"certificate schema `{Declared}` \
										 differs from row Schema `{}`",
											Row.Schema
										),
										Regen,
									));
								}
							}
						}
					},
				}
			},
		}
	}
}

/// Verify every provenance row and digest; return all findings.
pub fn Fn(Root:&Path) -> Result<Vec<Finding>, String> {
	let Ledger = crate::Gate::Generation::Discover::Generation_Read::Fn(Root)?;

	let mut Findings:Vec<Finding> = Vec::new();

	let mut Specs:Vec<Spec> = Vec::new();

	let mut Seen_IDs:BTreeMap<String, ()> = BTreeMap::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding(
				&Row.ID,
				"DuplicateID",
				"",
				String::from("generator id is declared twice"),
				&Row.Regen,
			));
		}

		let Spec = Spec {
			ID:Row.ID.clone(),

			Producer:Row.Producer.clone(),

			Version:Row.Version.clone(),

			Schema:Row.Schema.clone(),

			Certificate:Row.Certificate.clone(),

			Regen:Row.Regen.clone(),

			Policy:Row.Policy.clone(),

			Inputs:Row.Inputs.clone(),

			Outputs:Row.Outputs.clone(),
		};

		Validate_Metadata(Root, &Spec, &Row.Source, &mut Findings);

		Specs.push(Spec);
	}

	for Row in &Ledger.Artifacts {
		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding(
				&Row.ID,
				"DuplicateID",
				"",
				String::from("artifact id is declared twice"),
				&Row.Regen,
			));
		}

		let Spec = Spec {
			ID:Row.ID.clone(),

			Producer:Row.Producer.clone(),

			Version:Row.Version.clone(),

			Schema:Row.Schema.clone(),

			Certificate:Row.Certificate.clone(),

			Regen:Row.Regen.clone(),

			Policy:Row.Policy.clone(),

			Inputs:Row.Inputs.clone(),

			Outputs:Row.Outputs.clone(),
		};

		Validate_Metadata(Root, &Spec, &Row.Source, &mut Findings);

		Specs.push(Spec);
	}

	let Manifest_Path = Root.join(super::Contract::Manifest_Relative);

	if !Manifest_Path.is_file() {
		Findings.push(Finding(
			"Manifest",
			"MissingManifest",
			super::Contract::Manifest_Relative,
			format!("{} is missing", super::Contract::Manifest_Relative),
			super::Contract::Regen_Command,
		));

		Findings.sort_by(|A, B| {
			(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
		});

		return Ok(Findings);
	}

	let Manifest = super::Manifest::Read(Root)?;

	if Manifest.Schema != super::Contract::Manifest_Schema {
		Findings.push(Finding(
			"Manifest",
			"ManifestSchema",
			super::Contract::Manifest_Relative,
			format!(
				"schema `{}` is not `{}`",
				Manifest.Schema,
				super::Contract::Manifest_Schema
			),
			super::Contract::Regen_Command,
		));
	}

	let mut Recorded:BTreeMap<String, &super::Model::Entry::Struct> =
		BTreeMap::new();

	for Entry in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		if Recorded.insert(Entry.ID.clone(), Entry).is_some() {
			Findings.push(Finding(
				&Entry.ID,
				"DuplicateEntry",
				"",
				String::from("manifest records this id twice"),
				&Entry.Regen,
			));
		}
	}

	let Declared_IDs:BTreeMap<String, ()> =
		Specs.iter().map(|Each| (Each.ID.clone(), ())).collect();

	for (ID, Entry) in &Recorded {
		if !Declared_IDs.contains_key(ID) {
			Findings.push(Finding(
				ID,
				"UnknownEntry",
				"",
				String::from("manifest entry has no ledger row"),
				&Entry.Regen,
			));
		}
	}

	for Spec in &Specs {
		let Regen = match Spec.Regen.is_empty() {
			true => super::Contract::Regen_Command,

			false => Spec.Regen.as_str(),
		};

		let Some(Entry) = Recorded.get(&Spec.ID) else {
			Findings.push(Finding(
				&Spec.ID,
				"MissingEntry",
				"",
				String::from("no provenance record; regenerate the manifest"),
				Regen,
			));

			continue;
		};

		for (Field, Ledger_Value, Recorded_Value) in [
			("Producer", &Spec.Producer, &Entry.Producer),
			("Version", &Spec.Version, &Entry.Version),
			("Schema", &Spec.Schema, &Entry.Schema),
			("Regen", &Spec.Regen, &Entry.Regen),
			("Policy", &Spec.Policy, &Entry.Policy),
			("Certificate", &Spec.Certificate, &Entry.Certificate),
		] {
			if Ledger_Value != Recorded_Value {
				Findings.push(Finding(
					&Spec.ID,
					"MetadataDrift",
					"",
					format!(
						"{Field}: ledger `{Ledger_Value}` differs from \
						 manifest `{Recorded_Value}`"
					),
					Regen,
				));
			}
		}

		let Recorded_Inputs:BTreeMap<&str, &super::Model::Digest_Row::Struct> =
			Entry.Inputs.iter().map(|Each| (Each.Path.as_str(), Each)).collect();

		let Declared_Inputs:BTreeMap<&str, ()> = Spec
			.Inputs
			.iter()
			.map(|Each| (super::Digest::Clean(Each), ()))
			.collect();

		for Declared in &Spec.Inputs {
			let Path = super::Digest::Clean(Declared);

			if !Recorded_Inputs.contains_key(Path) {
				Findings.push(Finding(
					&Spec.ID,
					"ManifestInputMissing",
					Path,
					String::from("declared input has no recorded digest"),
					Regen,
				));

				continue;
			}

			let Some(Recorded) = Recorded_Inputs.get(Path) else {
				continue;
			};

			let Current = super::Digest::Input(Root, Declared);

			if Recorded.Kind == "Symbolic" || Current.Kind == "Symbolic" {
				if Recorded.Kind != Current.Kind {
					Findings.push(Finding(
						&Spec.ID,
						"StaleInput",
						Path,
						format!(
							"input `{Path}`: recorded {} now {}",
							Recorded.Kind, Current.Kind
						),
						Regen,
					));
				}

				continue;
			}

			if Recorded.Kind != Current.Kind
				|| Recorded.SHA256 != Current.SHA256
			{
				let Kind = match Current.Kind == "Missing" {
					true => "MissingInput",

					false => "StaleInput",
				};

				Findings.push(Finding(
					&Spec.ID,
					Kind,
					Path,
					format!(
						"input `{Path}`: recorded {} {} now {} {}",
						Recorded.Kind,
						Show(&Recorded.SHA256),
						Current.Kind,
						Show(&Current.SHA256)
					),
					Regen,
				));
			}
		}

		for Recorded in &Entry.Inputs {
			if !Declared_Inputs.contains_key(Recorded.Path.as_str()) {
				Findings.push(Finding(
					&Spec.ID,
					"ManifestInputExtra",
					&Recorded.Path,
					String::from(
						"manifest records an input the ledger no longer \
						 declares",
					),
					Regen,
				));
			}
		}

		let Recorded_Outputs:BTreeMap<&str, &super::Model::Digest_Row::Struct> =
			Entry
				.Outputs
				.iter()
				.map(|Each| (Each.Path.as_str(), Each))
				.collect();

		let Declared_Outputs:BTreeMap<&str, ()> =
			Spec.Outputs.iter().map(|Each| (Each.as_str(), ())).collect();

		for Path in &Spec.Outputs {
			if !Recorded_Outputs.contains_key(Path.as_str()) {
				// The provenance manifest is its own generator's output and
				// cannot record a digest of itself (see `Manifest::Build`);
				// accept the declared output without a recorded digest. Its
				// freshness is owned by the Derivation catalog check.
				if Spec.ID == super::Contract::Domain_ID
					&& Path.as_str() == super::Contract::Manifest_Relative
				{
					continue;
				}

				Findings.push(Finding(
					&Spec.ID,
					"ManifestOutputMissing",
					Path,
					String::from("declared output has no recorded digest"),
					Regen,
				));

				continue;
			}

			let Some(Recorded) = Recorded_Outputs.get(Path.as_str()) else {
				continue;
			};

			if let Err(Why) =
				super::Header::Fn(Root, Path, &Spec.Producer, &Spec.Version)
			{
				Findings.push(Finding(
					&Spec.ID,
					"HeaderMismatch",
					Path,
					Why,
					Regen,
				));
			}

			let Current = super::Digest::Output(Root, Path);

			if Recorded.Policy == "BuildOnly" && Current.Kind == "Missing" {
				continue;
			}

			if Current.Kind == "Missing" {
				Findings.push(Finding(
					&Spec.ID,
					"MissingOutput",
					Path,
					format!(
						"output `{Path}` is missing (recorded {} {})",
						Recorded.Kind,
						Show(&Recorded.SHA256)
					),
					Regen,
				));

				continue;
			}

			if Recorded.Kind != Current.Kind
				|| Recorded.SHA256 != Current.SHA256
				|| Recorded.Policy != Current.Policy
			{
				Findings.push(Finding(
					&Spec.ID,
					"DriftedOutput",
					Path,
					format!(
						"output `{Path}`: recorded {} {} now {} {}",
						Recorded.Kind,
						Show(&Recorded.SHA256),
						Current.Kind,
						Show(&Current.SHA256)
					),
					Regen,
				));
			}
		}

		for Recorded in &Entry.Outputs {
			if !Declared_Outputs.contains_key(Recorded.Path.as_str()) {
				Findings.push(Finding(
					&Spec.ID,
					"ManifestOutputExtra",
					&Recorded.Path,
					String::from(
						"manifest records an output the ledger no longer \
						 declares",
					),
					Regen,
				));
			}
		}
	}

	Findings.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Findings.dedup();

	Ok(Findings)
}

/// Gate form: succeed when there are no findings, otherwise name the first
/// finding with its regeneration step and the total count.
pub fn Gate(Root:&Path) -> Result<(), String> {
	let Findings = Fn(Root)?;

	match Findings.first() {
		None => Ok(()),

		Some(First) => {
			Err(format!(
				"{} [{}] {}: {} (regen: {}); {} provenance finding(s) total",
				First.ID,
				First.Kind,
				First.Path,
				First.Detail,
				First.Regen,
				Findings.len()
			))
		},
	}
}
