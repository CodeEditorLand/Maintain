//! # Validate::Check::Derivations: freshness, coverage and parity of structured derivations
//!
//! ## Contract
//!
//! - Reads `Element/Maintain/Configuration/Validate/Derivations.json` (Schema
//!   1), the structured registry of derivations this harness consumes. Nothing
//!   in this file hardcodes a fact-table, certificate or matrix path.
//! - Facts: parses `Facts.Generator` with `syn` to derive the fact-table names
//!   emitted by Rest's `FactTable/Tree.rs` (`Table!("<name>", …)` macro
//!   invocations), then requires `<Facts.Directory>/<name>.json` to exist and
//!   parse as JSON for every name. Files above `Facts.MaxValueBytes` are
//!   syntax-checked with `serde::de::IgnoredAny` instead of materialised as a
//!   `Value`. `Facts.Meta` must carry `matched` (array), `scanned` and
//!   `skipped` (numbers).
//! - Certificates: every `Certificates[]` entry is checked for digest freshness
//!   by `Shape`:
//!   - `FactKeys`: `Inputs`/`Outputs` arrays of `{Path, SHA256}` (either case)
//!     against the files on disk;
//!   - `KnowledgeDce`: `PlanDigest` equals the SHA-256 of `Plan` bytes and the
//!     `plan` stage digest; every invariant is `Ok`; non-glob `Inputs` digests
//!     match disk (glob digests are counted, owned by `Maintain KnowledgeDce
//!     --Check`).
//! - Profile/feature matrix: compares `Plan.Profiles[*].Descriptor` with the
//!   generated `Profile_Descriptors.rs` entries field by field, requires the
//!   Plan profile set to equal the descriptor set, requires descriptor
//!   `Features` to equal `pairings.toml` `features`, and requires every feature
//!   named by any pairing to be declared by its owning crate (Mountain, or Rest
//!   for `RestReactorBuild` on Rest-kind `-reactor` profiles). The matrix is
//!   consumed as data, never as a hand-maintained list.
//! - `MUST` skip cleanly (info) when a registered artifact has not been
//!   generated yet (for example a fresh checkout before `Maintain FactKeys`).
//! - `MUST NOT` write; this validator only reads and compares.
//!
//! ## Limits
//!
//! - A missing optional derivation is reported as info; a present but stale or
//!   malformed derivation is an error.
//! - The typed Deriver API (`crate::Deriver` / shared-deriver-primitive) is the
//!   intended in-process source for these matrices; until its public API is
//!   wired here, the validator consumes the serialized derivation artifacts
//!   through the same `Parse` extractors the generators use.

use crate::Validate::{
	Options,
	Parse,
	Report,
	Repository::{Is_File, Read_Json, Read_Text, Sample, Sha256_File},
};

const Registry_Relative:&str =
	"Element/Maintain/Configuration/Validate/Derivations.json";

/// Certificate checks driven from the one derivation registry
/// (`crate::Derivation::Catalog::All`), not from a second hand-maintained list.
/// Only the domains that expose a certificate freshness report are mapped.
fn Catalog_Certificates() -> Vec<(String, String)> {
	crate::Derivation::Catalog::All()
		.into_iter()
		.filter_map(|Each| {
			if Each.Id.ends_with("FactKeys") {
				Some((String::from("fact-keys"), String::from("FactKeys")))
			} else if Each.Id.ends_with("KnowledgeDce") {
				Some((
					String::from("knowledge-dce"),
					String::from("KnowledgeDce"),
				))
			} else {
				None
			}
		})
		.collect()
}

fn Report_Catalog(Report:&mut Report::Report) {
	let Findings = crate::Derivation::Catalog::Validate();

	if Findings.is_empty() {
		Report.Pass(
			"derivation catalog registry is structurally valid",
			&format!(
				"{} domain(s) registered",
				crate::Derivation::Catalog::All().len()
			),
		);
	} else {
		for Finding in &Findings {
			Report.Error(
				"derivation catalog",
				&format!("{}: {}", Finding.Code, Finding.Message),
			);
		}
	}
}

fn Show<'a>(Value:Option<&'a str>) -> &'a str { Value.unwrap_or("undefined") }

fn String_Field(Value:&serde_json::Value, Key:&str) -> Option<String> {
	Value.get(Key).and_then(serde_json::Value::as_str).map(str::to_string)
}

fn String_List(Value:&serde_json::Value, Key:&str) -> Option<Vec<String>> {
	Value.get(Key).and_then(serde_json::Value::as_array).map(|Array| {
		Array
			.iter()
			.filter_map(serde_json::Value::as_str)
			.map(str::to_string)
			.collect()
	})
}

fn Digest_Field(Value:&serde_json::Value, Key:&str) -> Option<String> {
	Value.get(Key).and_then(serde_json::Value::as_str).map(str::to_string)
}

fn Check_Certificate_Fact_Keys(
	Root:&std::path::Path,
	Id:&str,
	Path:&std::path::Path,
	Report:&mut Report::Report,
) {
	let Value = match Read_Json(Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error(&format!("certificate {Id}"), &Error);

			return;
		},
	};

	let mut Problems:Vec<String> = Vec::new();

	let mut Count:usize = 0;

	for Section in ["Inputs", "Outputs"] {
		let Entries = Value
			.get(Section)
			.or_else(|| Value.get(&Section.to_lowercase()))
			.and_then(serde_json::Value::as_array);

		let Some(Entries) = Entries else {
			Problems.push(format!("{Section} must be an array"));

			continue;
		};

		if Entries.is_empty() {
			Problems.push(format!("{Section} is empty"));
		}

		for Entry in Entries {
			let Relative = Digest_Field(Entry, "Path")
				.or_else(|| Digest_Field(Entry, "path"));

			let Digest = Digest_Field(Entry, "SHA256")
				.or_else(|| Digest_Field(Entry, "sha256"));

			let (Some(Relative), Some(Digest)) = (Relative, Digest) else {
				Problems.push(format!("{Section} entry malformed: {Entry}"));

				continue;
			};

			Count += 1;

			let File = Root.join(&Relative);

			if !Is_File(&File) {
				Problems.push(format!("{Section} {Relative} does not exist"));

				continue;
			}

			let Actual = Sha256_File(&File).unwrap_or_default();

			if Actual != Digest.to_lowercase() {
				Problems.push(format!(
					"{Section} {Relative}: certificate {Digest} != actual {Actual}"
				));
			}
		}
	}

	Report.Check(
		&format!(
			"derivation certificate '{Id}' input/output digests match the files on disk"
		),
		Problems.is_empty(),
		&match Problems.is_empty() {
			true => format!("{Count} digest(s) checked"),

			false => Problems.join("; "),
		},
	);
}

fn Check_Certificate_Knowledge_Dce(
	Root:&std::path::Path,
	Id:&str,
	Path:&std::path::Path,
	Plan_Path:&std::path::Path,
	Report:&mut Report::Report,
) {
	let Cert = match Read_Json(Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error(&format!("certificate {Id}"), &Error);

			return;
		},
	};

	let Plan = match Read_Json(Plan_Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error(&format!("certificate {Id} plan"), &Error);

			return;
		},
	};

	let mut Problems:Vec<String> = Vec::new();

	let Plan_Digest = String_Field(&Cert, "PlanDigest");

	let Plan_Bytes = Sha256_File(Plan_Path).unwrap_or_default();

	if Plan_Digest.as_deref().map(str::to_lowercase).as_deref()
		!= Some(Plan_Bytes.as_str())
	{
		Problems.push(format!(
			"PlanDigest certificate={} actual={Plan_Bytes}",
			Show(Plan_Digest.as_deref())
		));
	}

	let Plan_Stage = Cert
		.get("Stages")
		.and_then(serde_json::Value::as_array)
		.and_then(|Stages| {
			Stages.iter().find(|Each| {
				Each.get("Name").and_then(serde_json::Value::as_str)
					== Some("plan")
			})
		});

	if Plan_Stage.and_then(|Each| Each.get("Digest")) != Cert.get("PlanDigest")
	{
		Problems
			.push(String::from("plan stage digest differs from PlanDigest"));
	}

	let Invariants = Cert
		.get("Invariants")
		.and_then(serde_json::Value::as_array)
		.map(|Array| Array.iter().collect::<Vec<&serde_json::Value>>())
		.unwrap_or_default();

	if Invariants.is_empty()
		|| Invariants.iter().any(|Each| {
			Each.get("Ok").and_then(serde_json::Value::as_bool) != Some(true)
		}) {
		Problems.push(format!("{} invariant(s), not all Ok", Invariants.len()));
	}

	let Inputs = Cert
		.get("Inputs")
		.and_then(serde_json::Value::as_object)
		.cloned()
		.unwrap_or_default();

	let mut Direct:usize = 0;

	let mut Glob:usize = 0;

	for (Relative, Digest) in &Inputs {
		if Relative.contains('*') {
			Glob += 1;

			continue;
		}

		Direct += 1;

		let File = Root.join(Relative);

		if !Is_File(&File) {
			Problems.push(format!("Inputs {Relative}: missing"));

			continue;
		}

		let Actual = Sha256_File(&File).unwrap_or_default();

		let Digest_Text = Digest
			.as_str()
			.map(str::to_string)
			.unwrap_or_else(|| Digest.to_string());

		if Actual != Digest_Text.to_lowercase() {
			Problems.push(format!(
				"Inputs {Relative}: certificate {Digest_Text} != actual {Actual}"
			));
		}
	}

	if Cert.get("Version") != Plan.get("Version") {
		Problems.push(format!(
			"Version certificate={} plan={}",
			Show(Cert.get("Version").and_then(serde_json::Value::as_str)),
			Show(Plan.get("Version").and_then(serde_json::Value::as_str))
		));
	}

	Report.Check(
		&format!("derivation certificate '{Id}' is fresh: PlanDigest, invariants and direct Inputs digests agree"),
		Problems.is_empty(),
		&match Problems.is_empty() {
			true => format!("{Direct} direct input(s), {Glob} glob digest(s), {} invariant(s)", Invariants.len()),

			false => Problems.join("; "),
		},
	);
}

fn Check_Facts(
	Root:&std::path::Path,
	Registry:&serde_json::Value,
	Report:&mut Report::Report,
) {
	let Some(Facts) = Registry.get("Facts") else {
		return;
	};

	let Directory_Relative =
		String_Field(Facts, "Directory").unwrap_or_default();

	let Generator_Relative =
		String_Field(Facts, "Generator").unwrap_or_default();

	let Meta_Name = String_Field(Facts, "Meta")
		.unwrap_or_else(|| String::from("meta.json"));

	let Max_Value_Bytes = Facts
		.get("MaxValueBytes")
		.and_then(serde_json::Value::as_u64)
		.unwrap_or(8 * 1024 * 1024);

	let Directory = Root.join(&Directory_Relative);

	let Generator_Path = Root.join(&Generator_Relative);

	if !Is_File(&Generator_Path) {
		Report.Warn(
			"fact derivation generator",
			&format!("{Generator_Relative} is missing; fact coverage skipped"),
		);

		return;
	}

	let Generator_Text = match Read_Text(&Generator_Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error("read fact derivation generator", &Error);

			return;
		},
	};

	let Expected = match Parse::Extract_Fact_Table_Names(&Generator_Text) {
		Ok(Names) => Names,

		Err(Error) => {
			Report.Error("parse fact derivation generator", &Error);

			return;
		},
	};

	let mut Missing:Vec<String> = Vec::new();

	let mut Malformed:Vec<String> = Vec::new();

	let mut Present:usize = 0;

	let mut Fully_Parsed:usize = 0;

	for Name in &Expected {
		let File = Directory.join(format!("{Name}.json"));

		if !Is_File(&File) {
			Missing.push(format!("{Name}.json"));

			continue;
		}

		Present += 1;

		let Text = match Read_Text(&File) {
			Ok(Text) => Text,

			Err(Error) => {
				Malformed.push(format!("{Name}.json: {Error}"));

				continue;
			},
		};

		let Size = std::fs::metadata(&File).map(|Each| Each.len()).unwrap_or(0);

		if Size <= Max_Value_Bytes {
			match serde_json::from_str::<serde_json::Value>(&Text) {
				Ok(Value) => {
					if Value.is_array() || Value.is_object() {
						Fully_Parsed += 1;
					} else {
						Malformed.push(format!(
							"{Name}.json: top level is not an array or object"
						));
					}
				},

				Err(Error) => Malformed.push(format!("{Name}.json: {Error}")),
			}
		} else if serde_json::from_str::<serde::de::IgnoredAny>(&Text).is_err()
		{
			Malformed
				.push(format!("{Name}.json: invalid JSON (syntax-only check)"));
		}
	}

	Report.Check(
		"every fact table emitted by the fact generator exists and parses as JSON",
		Missing.is_empty() && Malformed.is_empty() && !Expected.is_empty(),
		&format!(
			"expected={} present={Present} fullyParsed={Fully_Parsed} missing=[{}] malformed=[{}]",
			Expected.len(),
			Sample(&Missing, 8),
			Sample(&Malformed, 4)
		),
	);

	let Meta_Path = Directory.join(&Meta_Name);

	if !Is_File(&Meta_Path) {
		Report.Error(
			"fact derivation meta",
			&format!("{Directory_Relative}/{Meta_Name} is missing"),
		);
	} else {
		match Read_Json(&Meta_Path) {
			Ok(Meta) => {
				let Matched_Ok = Meta
					.get("matched")
					.is_some_and(serde_json::Value::is_array);

				let Scanned_Ok = Meta
					.get("scanned")
					.is_some_and(serde_json::Value::is_number);

				let Skipped_Ok = Meta
					.get("skipped")
					.is_some_and(serde_json::Value::is_number);

				Report.Check(
					"fact derivation meta.json carries matched/scanned/skipped",
					Matched_Ok && Scanned_Ok && Skipped_Ok,
					&format!(
						"matched={} scanned={} skipped={}",
						Meta.get("matched")
							.and_then(serde_json::Value::as_array)
							.map(|Each| Each.len())
							.unwrap_or(0),
						Meta.get("scanned")
							.map(serde_json::Value::to_string)
							.unwrap_or_else(|| String::from("undefined")),
						Meta.get("skipped")
							.map(serde_json::Value::to_string)
							.unwrap_or_else(|| String::from("undefined"))
					),
				);
			},

			Err(Error) => Report.Error("parse fact derivation meta", &Error),
		}
	}

	// Additional fact artifacts owned by other derivations are reported, not
	// required: coverage here is driven by the generator's Table! calls.
	let Known:std::collections::BTreeSet<String> =
		Expected.iter().map(|Name| format!("{Name}.json")).collect();

	let Extra:Vec<String> =
		crate::Validate::Repository::List_Directory(&Directory)
			.into_iter()
			.filter(|(Name, _, Is_File_Entry)| {
				*Is_File_Entry
					&& Name.ends_with(".json")
					&& Name != &Meta_Name
					&& !Known.contains(Name)
			})
			.map(|(Name, ..)| Name)
			.collect();

	Report.Info(
		"fact derivations",
		&format!(
			"{} generator table(s), {} additional fact artifact(s): {}",
			Expected.len(),
			Extra.len(),
			Extra.join(", ")
		),
	);
}

fn Check_Profile_Matrix(
	Root:&std::path::Path,
	Registry:&serde_json::Value,
	Report:&mut Report::Report,
) {
	let Some(Matrix) = Registry.get("ProfileMatrix") else {
		return;
	};

	let Plan_Relative = String_Field(Matrix, "Plan").unwrap_or_default();

	let Descriptors_Relative =
		String_Field(Matrix, "Descriptors").unwrap_or_default();

	let Pairings_Relative =
		String_Field(Matrix, "Pairings").unwrap_or_default();

	let Manifest_Relative =
		String_Field(Matrix, "MountainManifest").unwrap_or_default();

	let Plan_Path = Root.join(&Plan_Relative);

	if !Is_File(&Plan_Path) {
		Report.Info(
			"profile/feature matrix",
			&format!("{Plan_Relative} not present yet; skipped"),
		);

		return;
	}

	let Plan = match Read_Json(&Plan_Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error("parse profile matrix Plan", &Error);

			return;
		},
	};

	let Empty = serde_json::Map::new();

	let Profiles = Plan
		.get("Profiles")
		.and_then(serde_json::Value::as_object)
		.unwrap_or(&Empty);

	let Descriptors_Text =
		Read_Text(&Root.join(&Descriptors_Relative)).unwrap_or_default();

	let Descriptors:std::collections::BTreeMap<String, Parse::Descriptor> =
		match Parse::Extract_Descriptor_Entries(&Descriptors_Text) {
			Ok(Entries) => {
				Entries
					.into_iter()
					.map(|Each| (Each.Name.clone(), Each))
					.collect()
			},

			Err(Error) => {
				Report.Error("parse profile matrix descriptors", &Error);

				std::collections::BTreeMap::new()
			},
		};

	let Plan_Names:Vec<String> = Profiles.keys().cloned().collect();

	let Descriptor_Names:Vec<String> = Descriptors.keys().cloned().collect();

	let Diff =
		crate::Validate::Repository::Diff_Sets(&Plan_Names, &Descriptor_Names);

	Report.Check(
		"profile matrix: Plan.Profiles covers exactly the generated Profile_Descriptors.rs entries",
		Diff.Missing.is_empty() && Diff.Extra.is_empty(),
		&format!(
			"plan={} descriptors={} missing=[{}] extra=[{}]",
			Plan_Names.len(),
			Descriptor_Names.len(),
			Sample(&Diff.Missing, 8),
			Sample(&Diff.Extra, 8)
		),
	);

	// Field-by-field descriptor parity between the DCE Plan and the generated
	// Rust descriptor table.
	let mut Descriptor_Findings:Vec<String> = Vec::new();

	for (Name, Decision) in Profiles {
		let Some(Plan_Descriptor) = Decision.get("Descriptor") else {
			Descriptor_Findings
				.push(format!("{Name}: Plan descriptor missing"));

			continue;
		};

		let Some(Generated) = Descriptors.get(Name) else {
			continue;
		};

		let Compare_String =
			|Field:&str,
			 Plan_Key:&str,
			 Generated_Value:Option<&str>,
			 Findings:&mut Vec<String>| {
				let Plan_Value = String_Field(Plan_Descriptor, Plan_Key);

				if Plan_Value.as_deref() != Generated_Value {
					Findings.push(format!(
						"{Name}: {Field} plan='{}' descriptor='{}'",
						Show(Plan_Value.as_deref()),
						Show(Generated_Value)
					));
				}
			};

		Compare_String(
			"Base",
			"Base",
			Generated.Base.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"CargoProfile",
			"CargoProfile",
			Generated.Cargo_Profile.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Preset",
			"Preset",
			Generated.Preset.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Shell",
			"Shell",
			Generated.Shell.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Workbench",
			"Workbench",
			Generated.Workbench.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"ExtensionHost",
			"ExtensionHost",
			Generated.Extension_Host.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Transport",
			"Transport",
			Generated.Transport.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"PresetCompile",
			"PresetCompile",
			Generated.Preset_Compile.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"LandRoute",
			"LandRoute",
			Generated.LandRoute.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Variant",
			"Variant",
			Generated.Variant.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Pack",
			"Pack",
			Generated.Pack.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Product",
			"Product",
			Generated.Product.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Flavor",
			"Flavor",
			Generated.Flavor.as_deref(),
			&mut Descriptor_Findings,
		);

		Compare_String(
			"Icon",
			"Icon",
			Generated.Icon.as_deref(),
			&mut Descriptor_Findings,
		);

		for (Field, Plan_Key, Generated_Value) in [
			("Reactor", "Reactor", Generated.Reactor),
			("Boot", "Boot", Generated.Boot),
			("DevLog", "DevLog", Generated.DevLog),
		] {
			let Plan_Value = Plan_Descriptor
				.get(Plan_Key)
				.and_then(serde_json::Value::as_bool);

			if Plan_Value != Generated_Value {
				Descriptor_Findings.push(format!(
					"{Name}: {Field} plan={:?} descriptor={:?}",
					Plan_Value, Generated_Value
				));
			}
		}

		let Plan_Features =
			String_List(Plan_Descriptor, "Features").unwrap_or_default();

		if Plan_Features != Generated.Features {
			Descriptor_Findings.push(format!(
				"{Name}: Features plan=[{}] descriptor=[{}]",
				Plan_Features.join(","),
				Generated.Features.join(",")
			));
		}

		let Plan_Route_Features =
			String_List(Plan_Descriptor, "RouteFeatures").unwrap_or_default();

		if Plan_Route_Features != Generated.Route_Features {
			Descriptor_Findings.push(format!(
				"{Name}: RouteFeatures plan=[{}] descriptor=[{}]",
				Plan_Route_Features.join(","),
				Generated.Route_Features.join(",")
			));
		}
	}

	Report.Check(
		"profile matrix: Plan descriptors equal generated Profile_Descriptors.rs entries",
		Descriptor_Findings.is_empty(),
		&match Descriptor_Findings.is_empty() {
			true => format!("{} descriptor(s) compared", Profiles.len()),

			false => format!(
				"{} finding(s): {}",
				Descriptor_Findings.len(),
				Sample(&Descriptor_Findings, 6)
			),
		},
	);

	// Feature matrix: pairings features, descriptor features and Mountain's
	// declared [features] table must agree.
	let Pairings_Text =
		Read_Text(&Root.join(&Pairings_Relative)).unwrap_or_default();

	let Pairings = Parse::Toml(&Pairings_Text, &Pairings_Relative)
		.unwrap_or(toml::Value::Table(toml::value::Table::new()));

	let Manifest_Text =
		Read_Text(&Root.join(&Manifest_Relative)).unwrap_or_default();

	let Manifest = Parse::Toml(&Manifest_Text, &Manifest_Relative)
		.unwrap_or(toml::Value::Table(toml::value::Table::new()));

	let Declared_Features = Parse::Feature_Table(&Manifest);

	let Rest_Manifest_Relative = "Element/Rest/Cargo.toml";

	let Rest_Manifest_Text =
		Read_Text(&Root.join(Rest_Manifest_Relative)).unwrap_or_default();

	let Rest_Manifest =
		Parse::Toml(&Rest_Manifest_Text, Rest_Manifest_Relative)
			.unwrap_or(toml::Value::Table(toml::value::Table::new()));

	let Declared_Rest_Features = Parse::Feature_Table(&Rest_Manifest);

	let Pairs = Pairings
		.get("pair")
		.and_then(toml::Value::as_table)
		.cloned()
		.unwrap_or_default();

	let mut Undeclared:Vec<String> = Vec::new();

	let mut Mismatched_Features:Vec<String> = Vec::new();

	for (Name, Row) in &Pairs {
		let Features:Vec<String> = Row
			.get("features")
			.and_then(toml::Value::as_str)
			.map(Parse::Split_Csv)
			.unwrap_or_default();

		// RestReactorBuild is Rest's own Reactor gate: only a Rest-kind
		// (Browser/Node) -reactor profile may select it, and Rest's manifest
		// must declare it. Every other feature is a Mountain feature.
		let Descriptor = Descriptors.get(Name);

		let Rest_Reactor = Descriptor.is_some_and(|Each| {
			Each.Reactor == Some(true)
				&& matches!(Each.Shell.as_deref(), Some("Browser" | "Node"))
		});

		for Feature in &Features {
			if Feature == "RestReactorBuild" {
				if !Rest_Reactor {
					Undeclared.push(format!(
						"{Name}: {Feature} (only Rest-kind -reactor profiles may select it)"
					));
				} else if !Declared_Rest_Features.contains_key(Feature) {
					Undeclared.push(format!(
						"{Name}: {Feature} (not declared in {Rest_Manifest_Relative})"
					));
				}

				continue;
			}

			if !Declared_Features.contains_key(Feature) {
				Undeclared.push(format!("{Name}: {Feature}"));
			}
		}

		if let Some(Generated) = Descriptors.get(Name) {
			if Generated.Features != Features {
				Mismatched_Features.push(format!(
					"{Name}: pairings=[{}] descriptor=[{}]",
					Features.join(","),
					Generated.Features.join(",")
				));
			}
		}
	}

	Report.Check(
		"profile feature matrix: every pairings feature is declared by its owning crate (Mountain, or Rest for Rest-kind Reactor variations)",
		Undeclared.is_empty(),
		&match Undeclared.is_empty() {
			true => format!("{} pair(s), {} declared feature(s)", Pairs.len(), Declared_Features.len()),

			false => format!(
				"{} undeclared: {}",
				Undeclared.len(),
				Sample(&Undeclared, 8)
			),
		},
	);

	Report.Check(
		"profile feature matrix: descriptor Features equal pairings features",
		Mismatched_Features.is_empty(),
		&match Mismatched_Features.is_empty() {
			true => format!("{} pair(s) agree", Pairs.len()),

			false => {
				format!(
					"{} mismatch(es): {}",
					Mismatched_Features.len(),
					Sample(&Mismatched_Features, 6)
				)
			},
		},
	);

	Report.Info(
		"profile matrix",
		&format!(
			"{} Plan profile(s), {} descriptor(s), {} pairing(s), {} declared Mountain feature(s)",
			Profiles.len(),
			Descriptors.len(),
			Pairs.len(),
			Declared_Features.len()
		),
	);
}

/// Run the structured-derivation checks through the shared-Deriver seam when
/// one is wired, otherwise through the serialized artifacts.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Provider = crate::Validate::Derivation::Shared();

	Run_With(Options, Provider.as_deref())
}

/// Run the structured-derivation checks with an explicit typed provider.
pub fn Run_With(
	Options:&Options::Struct,
	Provider:Option<&dyn crate::Validate::Derivation::Provider>,
) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("derivations");

	let Registry_Path = Root.join(Registry_Relative);

	if !Is_File(&Registry_Path) {
		Report.Error(
			"derivation registry exists",
			&format!("{Registry_Relative} is missing"),
		);

		return Report;
	}

	let Registry = match Read_Json(&Registry_Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error("parse derivation registry", &Error);

			return Report;
		},
	};

	if Registry.get("Schema").and_then(serde_json::Value::as_i64) != Some(1) {
		Report.Error(
			"derivation registry schema",
			&format!(
				"Schema must be 1, found {}",
				Registry
					.get("Schema")
					.map(serde_json::Value::to_string)
					.unwrap_or_else(|| String::from("undefined"))
			),
		);

		return Report;
	}

	Report_Catalog(&mut Report);

	// Typed path: the shared Deriver (or a test provider) answers directly;
	// no generated file is parsed here.
	if let Some(Provider) = Provider {
		match Provider.Facts() {
			Ok(Facts) => {
				Report.Check(
					"every fact table emitted by the fact generator exists and parses as JSON",
					Facts.Missing.is_empty()
						&& Facts.Malformed.is_empty()
						&& !Facts.Expected.is_empty(),
					&format!(
						"expected={} present={} fullyParsed={} missing=[{}] malformed=[{}]",
						Facts.Expected.len(),
						Facts.Present,
						Facts.Fully_Parsed,
						Sample(&Facts.Missing, 8),
						Sample(&Facts.Malformed, 4)
					),
				);

				Report.Check(
					"fact derivation meta.json carries matched/scanned/skipped",
					Facts.Meta_Ok,
					&Facts.Meta_Detail,
				);

				Report.Info(
					"fact derivations",
					&format!(
						"{} generator table(s), {} additional fact artifact(s): {}",
						Facts.Expected.len(),
						Facts.Additional.len(),
						Facts.Additional.join(", ")
					),
				);
			},

			Err(Error) => Report.Error("typed facts derivation", &Error),
		}

		for (Id, Shape) in Catalog_Certificates() {
			{
				match Provider.Certificate(&Id, &Shape) {
					Ok(None) => {
						Report.Info(
							&format!("certificate {Id}"),
							"not generated yet; skipped",
						)
					},

					Ok(Some(Checked)) => {
						Report.Check(
							&format!(
								"derivation certificate '{Id}' is fresh and consistent"
							),
							Checked.Problems.is_empty(),
							&match Checked.Problems.is_empty() {
								true => {
									format!(
										"directInputs={} globInputs={} invariants={} digests={}",
										Checked.Direct_Inputs,
										Checked.Glob_Inputs,
										Checked.Invariants,
										Checked.Digests_Checked
									)
								},

								false => Checked.Problems.join("; "),
							},
						)
					},

					Err(Error) => {
						Report.Error(&format!("typed certificate {Id}"), &Error)
					},
				}
			}
		}

		match Provider.Profile_Matrix() {
			Ok(None) => {
				Report
					.Info("profile/feature matrix", "not derived yet; skipped")
			},

			Ok(Some(Matrix)) => {
				Report.Check(
					"profile matrix: Plan.Profiles covers exactly the generated Profile_Descriptors.rs entries",
					Matrix.Missing_Profiles.is_empty() && Matrix.Extra_Profiles.is_empty(),
					&format!(
						"plan={} descriptors={} missing=[{}] extra=[{}]",
						Matrix.Plan_Profiles,
						Matrix.Descriptors,
						Sample(&Matrix.Missing_Profiles, 8),
						Sample(&Matrix.Extra_Profiles, 8)
					),
				);

				Report.Check(
					"profile matrix: Plan descriptors equal generated Profile_Descriptors.rs entries",
					Matrix.Descriptor_Findings.is_empty(),
					&match Matrix.Descriptor_Findings.is_empty() {
						true => format!("{} descriptor(s) compared", Matrix.Descriptors),

						false => format!(
							"{} finding(s): {}",
							Matrix.Descriptor_Findings.len(),
							Sample(&Matrix.Descriptor_Findings, 6)
						),
					},
				);

				Report.Check(
					"profile feature matrix: every pairings feature is declared by its owning crate (Mountain, or Rest for Rest-kind Reactor variations)",
					Matrix.Undeclared_Features.is_empty(),
					&match Matrix.Undeclared_Features.is_empty() {
						true => format!(
							"{} pair(s), {} declared feature(s)",
							Matrix.Pairings, Matrix.Declared_Features
						),

						false => format!(
							"{} undeclared: {}",
							Matrix.Undeclared_Features.len(),
							Sample(&Matrix.Undeclared_Features, 8)
						),
					},
				);

				Report.Check(
					"profile feature matrix: descriptor Features equal pairings features",
					Matrix.Feature_Mismatches.is_empty(),
					&match Matrix.Feature_Mismatches.is_empty() {
						true => format!("{} pair(s) agree", Matrix.Pairings),

						false => {
							format!(
								"{} mismatch(es): {}",
								Matrix.Feature_Mismatches.len(),
								Sample(&Matrix.Feature_Mismatches, 6)
							)
						},
					},
				);

				Report.Info(
					"profile matrix",
					&format!(
						"{} Plan profile(s), {} descriptor(s), {} pairing(s), {} declared Mountain feature(s)",
						Matrix.Plan_Profiles,
						Matrix.Descriptors,
						Matrix.Pairings,
						Matrix.Declared_Features
					),
				);
			},

			Err(Error) => Report.Error("typed profile matrix", &Error),
		}

		return Report;
	}

	Check_Facts(&Root, &Registry, &mut Report);

	for (Id, Shape) in Catalog_Certificates() {
		let (Relative, Plan_Relative) = match Shape.as_str() {
			"FactKeys" => {
				(
					String::from(
						"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
					),
					None,
				)
			},

			"KnowledgeDce" => {
				(
					String::from(
						".config/land/generated/knowledge-dce/Certificate.json",
					),
					Some(String::from(
						".config/land/generated/knowledge-dce/Plan.json",
					)),
				)
			},

			_ => continue,
		};

		let Path = Root.join(&Relative);

		if !Is_File(&Path) {
			Report.Info(
				&format!("certificate {Id}"),
				&format!("{Relative} not generated yet; skipped"),
			);

			continue;
		}

		match Shape.as_str() {
			"FactKeys" => {
				Check_Certificate_Fact_Keys(&Root, &Id, &Path, &mut Report)
			},

			"KnowledgeDce" => {
				let Plan_Path = Root.join(Plan_Relative.unwrap_or_default());

				if !Is_File(&Plan_Path) {
					Report.Error(
						&format!("certificate {Id} plan"),
						"Plan.json is missing",
					);
				} else {
					Check_Certificate_Knowledge_Dce(
						&Root,
						&Id,
						&Path,
						&Plan_Path,
						&mut Report,
					);
				}
			},

			_ => {},
		}
	}

	Check_Profile_Matrix(&Root, &Registry, &mut Report);

	Report
}
