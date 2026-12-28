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
//! - Catalog: the registry's `Catalog` section is metadata only (schema tag,
//!   ledger path and domain count) and is validated against
//!   `crate::Derivation::Catalog`; `Catalog::Ledger_Findings(Root)` enforces
//!   that every registered domain has exactly one matching ledger row
//!   (`Generators[]` for a scanned generator, otherwise `Artifacts[]`) in
//!   `Element/Maintain/Model/Generation.json` (producer, source, schema,
//!   certificate, inputs, outputs, regen, policy, gate).
//! - Certificates: every catalog domain whose `Ledger.Certificate` is non-empty
//!   is checked through one generic canonical path, with no per-domain shape
//!   table: the typed provider derives through the registered domain, compares
//!   the committed `Land.Certificate/1` document with the fresh engine
//!   certificate through `Hosted::Derivation::Drift::Verify_Certificate_With`
//!   (structural `Verify`, `Fresh_With`, authority and canonical
//!   `Hosted::Provenance::Emit::JSON` equality) and compares every rendered
//!   artifact with disk through the catalog's own `Check`. Findings are typed
//!   `Drift::Finding` rows (`CertificateDrift`, `CertificateProblem`,
//!   `StaleOutput`, `MissingOutput`, `FindingError`). The file-level fallback
//!   (no typed provider) parses the committed certificate at the catalog path
//!   and runs the same typed `Hosted::Certificate::Verify`/`Fresh` checks.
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
//! - `Run` uses the typed `Validate::Derivation::Shared` provider when the Land
//!   root resolves; `Run_With(…, None)` is the file-level fallback. The
//!   profile-matrix parity still reads the generated descriptor/pairings files
//!   as data (the typed matrix report owns the same comparison).

use crate::Validate::{
	Options,
	Parse,
	Report,
	Repository::{Is_File, Read_JSON, Read_Text, Sample},
};

const Registry_Relative:&str =
	"Element/Maintain/Configuration/Validate/Derivations.json";

/// Certificate checks driven from the one derivation registry
/// (`crate::Derivation::Catalog::All`), not from a second hand-maintained list.
/// Every domain whose catalog row declares a canonical certificate artifact is
/// covered by the same generic check, whatever its certificate shape was
/// before the canonical `Land.Certificate/1` unification.
fn Catalog_Certificates() -> Vec<String> {
	crate::Derivation::Catalog::All()
		.into_iter()
		.filter(|Each| !Each.Ledger.Certificate.is_empty())
		.map(|Each| Each.ID.to_string())
		.collect()
}

fn Report_Catalog(
	Root:&std::path::Path,

	Registry:&serde_json::Value,

	Report:&mut Report::Report,
) {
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

	// `Derivations.json` carries only catalog metadata, validated against the
	// catalog itself: schema tag, ledger path and the registered domain count
	// are never trusted as an independent list.
	let Some(Metadata) = Registry.get("Catalog") else {
		Report.Error(
			"derivation registry catalog metadata",
			"Derivations.json has no Catalog section",
		);

		return;
	};

	let Schema = String_Field(Metadata, "Schema").unwrap_or_default();

	Report.Check(
		"derivation registry Catalog.Schema equals the derivation catalog schema",
		Schema == crate::Derivation::Catalog::Schema,
		&format!(
			"expected `{}`, found `{Schema}`",
			crate::Derivation::Catalog::Schema
		),
	);

	let Ledger = String_Field(Metadata, "Ledger").unwrap_or_default();

	Report.Check(
		"derivation registry Catalog.Ledger equals the provenance ledger path",
		Ledger == crate::Provenance::Contract::Ledger_Relative,
		&format!(
			"expected `{}`, found `{Ledger}`",
			crate::Provenance::Contract::Ledger_Relative
		),
	);

	let Declared = Metadata
		.get("DomainCount")
		.and_then(serde_json::Value::as_u64)
		.unwrap_or(0) as usize;

	let Actual = crate::Derivation::Catalog::All().len();

	Report.Check(
		"derivation registry Catalog.DomainCount equals the registered catalog domains",

		Declared == Actual,

		&format!("declared={Declared} catalog={Actual}"),
	);

	// The generation ledger's Catalog-owned `Artifacts[]` rows must mirror the
	// catalog projection exactly (missing, duplicate or drifted rows fail).
	let Ledger_Findings = crate::Derivation::Catalog::Ledger_Findings(Root);

	if Ledger_Findings.is_empty() {
		Report.Pass(
			"generation ledger Artifacts mirrors the derivation catalog projection",
			&format!("{Actual} catalog domain row(s) match"),
		);
	} else {
		for Finding in &Ledger_Findings {
			Report.Error(
				"derivation catalog ledger",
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

/// File-level fallback when no typed provider is available: verify one
/// committed canonical certificate and its recorded digests directly through
/// `Hosted::Certificate`. The path comes from the catalog row, never from a
/// per-domain table here.
fn Check_Certificate_Artifact(
	Root:&std::path::Path,

	ID:&str,

	Relative:&str,

	Report:&mut Report::Report,
) {
	let Path = Root.join(Relative);

	if !Is_File(&Path) {
		Report.Info(
			&format!("certificate {ID}"),
			&format!("{Relative} not generated yet; skipped"),
		);

		return;
	}

	let Text = match Read_Text(&Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error(&format!("certificate {ID}"), &Error);

			return;
		},
	};

	let Certificate = match Hosted::Certificate::Parse(&Text) {
		Ok(Certificate) => Certificate,

		Err(Error) => {
			Report.Error(
				&format!("certificate {ID}"),
				&format!("{Relative}: {Error}"),
			);

			return;
		},
	};

	let mut Problems:Vec<String> = Vec::new();

	for Problem in Hosted::Certificate::Verify(&Certificate)
		.into_iter()
		.chain(crate::Provenance::Digest::Fresh_Certificate(&Certificate, Root))
	{
		Problems.push(format!(
			"certificate {} {}: {}",
			Problem.Code, Problem.Path, Problem.Detail
		));
	}

	let Is_Glob = |Each:&Hosted::Certificate::DigestRow| {
		Each.Kind == "Glob" || Each.Path.contains('*')
	};

	let Direct =
		Certificate.Inputs.iter().filter(|Each| !Is_Glob(Each)).count();

	let Glob = Certificate.Inputs.iter().filter(|Each| Is_Glob(Each)).count();

	Report.Check(
		&format!(
			"derivation certificate '{ID}' is fresh and structurally valid"
		),
		Problems.is_empty(),
		&match Problems.is_empty() {
			true => {
				format!(
					"directInputs={Direct} globInputs={Glob} invariants={} digests={}",
					Certificate.Invariants.len(),
					Certificate.Inputs.len() + Certificate.Outputs.len()
				)
			},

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
		match Read_JSON(&Meta_Path) {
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

	let Plan = match crate::KnowledgeDCE::Rows::Read_Plan(Root) {
		Ok(Some(Value)) => Value,

		Ok(None) => {
			Report.Info(
				"profile/feature matrix",
				&format!("{Plan_Relative} rows not present yet; skipped"),
			);

			return;
		},

		Err(Error) => {
			Report.Error("read Derived::KnowledgeDCEPlan rows", &Error);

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

	let Pairings = Parse::TOML(&Pairings_Text, &Pairings_Relative)
		.unwrap_or(toml::Value::Table(toml::value::Table::new()));

	let Manifest_Text =
		Read_Text(&Root.join(&Manifest_Relative)).unwrap_or_default();

	let Manifest = Parse::TOML(&Manifest_Text, &Manifest_Relative)
		.unwrap_or(toml::Value::Table(toml::value::Table::new()));

	let Declared_Features = Parse::Feature_Table(&Manifest);

	let Rest_Manifest_Relative = "Element/Rest/Cargo.toml";

	let Rest_Manifest_Text =
		Read_Text(&Root.join(Rest_Manifest_Relative)).unwrap_or_default();

	let Rest_Manifest =
		Parse::TOML(&Rest_Manifest_Text, Rest_Manifest_Relative)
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

	let Registry = match Read_JSON(&Registry_Path) {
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

	Report_Catalog(&Root, &Registry, &mut Report);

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

		for ID in Catalog_Certificates() {
			{
				match Provider.Certificate(&ID) {
					Ok(None) => {
						Report.Info(
							&format!("certificate {ID}"),
							"not generated yet; skipped",
						)
					},

					Ok(Some(Checked)) => {
						let Messages:Vec<String> = Checked
							.Findings
							.iter()
							.map(|Each| {
								format!(
									"{} {}: {}",
									Each.Kind, Each.Subject, Each.Detail
								)
							})
							.collect();

						Report.Check(
							&format!(
								"derivation certificate '{ID}' is fresh and consistent"
							),
							Checked.Findings.is_empty(),
							&match Checked.Findings.is_empty() {
								true => {
									format!(
										"directInputs={} globInputs={} invariants={} digests={}",
										Checked.Direct_Inputs,
										Checked.Glob_Inputs,
										Checked.Invariants,
										Checked.Digests_Checked
									)
								},

								false => Messages.join("; "),
							},
						)
					},

					Err(Error) => {
						Report.Error(&format!("typed certificate {ID}"), &Error)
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

	for ID in Catalog_Certificates() {
		let Some(Entry) = crate::Derivation::Catalog::Find(&ID) else {
			continue;
		};

		Check_Certificate_Artifact(
			&Root,
			&ID,
			Entry.Ledger.Certificate,
			&mut Report,
		);
	}

	Check_Profile_Matrix(&Root, &Registry, &mut Report);

	Report
}
