//! # Validate::Derivation: typed derivation facade for the shared Deriver
//!
//! ## Contract
//!
//! - `Provider`: the object-safe seam between validators and derivation
//!   engines. A validator calls `Facts`, `Certificate` or `Profile_Matrix` and
//!   receives the typed reports below; it never needs to know whether the
//!   answer came from an in-process `Hosted::Derivation::Machine` or from the
//!   serialized artifacts under the repository root.
//! - `Fact_Inventory`: the fact-table names derived from the generator's
//!   `Table!` calls plus which of them are present, fully parsed, missing or
//!   malformed.
//! - `Certificate_Report`: one derivation certificate's freshness result:
//!   problems, direct/glob input counts and invariant count.
//! - `Matrix_Report`: the profile/feature matrix parity result: profile and
//!   descriptor counts, descriptor findings, undeclared features and feature
//!   mismatches.
//! - `Shared`: the machine-backed provider over the landed
//!   `Hosted::Derivation::Machine` and the typed Maintain domains
//!   (`crate::Derivation::FactKeys::Domain`,
//!   `crate::Derivation::KnowledgeDce::Domain`). It resolves the root through
//!   `Runtime::Root::Fn::Fn` and returns `None` when the root cannot be found,
//!   so `Derivations::Run` falls back to its file readers instead of failing.
//! - `MUST NOT` hold state or write anything (mechanism: read-only methods;
//!   `Machine::Derive` writes nothing).
//!
//! ## Limits
//!
//! - `Facts` has no typed Deriver domain yet (the fact scan is owned by Rest's
//!   `FactTable/Tree.rs`); the provider keeps the file fallback inside itself:
//!   it derives the expected table names from the generator's `Table!` tokens
//!   and checks the generated fact files, exactly as the file path does.
//! - `Certificate("fact-keys")` derives through
//!   `crate::Derivation::FactKeys::Domain` and compares the typed output with
//!   the committed `Keys.rs` and certificate; `Certificate("knowledge-dce")`
//!   derives through `crate::Derivation::KnowledgeDce::Domain` and checks the
//!   typed Plan/Certificate/State, invariants, PlanDigest, plan stage digest
//!   and direct input digests.
//! - `Profile_Matrix` takes the Plan from the typed KnowledgeDce output and
//!   reads the generated descriptor/pairings/manifest files for the matrix
//!   parity; a typed profile/feature-matrix domain can replace that read later
//!   without changing this trait.
//! - The typed reports mirror the file-level diagnostics; they do not replace
//!   the independent re-derivation in `Knowledge_Dce_Parity` or the consumer
//!   checks in `Fact_Derived_Keys`.

use std::path::{Path, PathBuf};

use crate::Validate::{
	Parse,
	Repository::{
		Diff_Sets,
		Is_File,
		List_Directory,
		Read_Json,
		Read_Text,
		Sha256_File,
	},
};

/// Typed fact-derivation inventory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fact_Inventory {
	/// Table names derived from the generator source.
	pub Expected:Vec<String>,
	/// Table files present on disk or in the derivation result.
	pub Present:usize,
	/// Table files parsed into a full `Value`.
	pub Fully_Parsed:usize,
	/// Expected table files that are absent.
	pub Missing:Vec<String>,
	/// Present table files that are malformed.
	pub Malformed:Vec<String>,
	/// Whether the meta document carries `matched`, `scanned` and `skipped`.
	pub Meta_Ok:bool,
	/// Human-readable meta summary.
	pub Meta_Detail:String,
	/// Additional fact artifacts owned by other derivations.
	pub Additional:Vec<String>,
}

/// Typed certificate freshness report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Certificate_Report {
	/// Freshness or invariant problems; empty when fresh.
	pub Problems:Vec<String>,
	/// Direct inputs checked.
	pub Direct_Inputs:usize,
	/// Glob/directory inputs owned elsewhere.
	pub Glob_Inputs:usize,
	/// Certificate invariants observed.
	pub Invariants:usize,
	/// Digest entries checked (FactKeys shape).
	pub Digests_Checked:usize,
}

/// Typed profile/feature matrix report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Matrix_Report {
	/// Plan profiles observed.
	pub Plan_Profiles:usize,
	/// Generated descriptors observed.
	pub Descriptors:usize,
	/// Pairing rows observed.
	pub Pairings:usize,
	/// Mountain `[features]` declarations observed.
	pub Declared_Features:usize,
	/// Profile-set differences between Plan and descriptors.
	pub Missing_Profiles:Vec<String>,
	/// Profiles present in descriptors but absent from the Plan.
	pub Extra_Profiles:Vec<String>,
	/// Field-by-field descriptor disagreements.
	pub Descriptor_Findings:Vec<String>,
	/// Pairings features not declared by Mountain.
	pub Undeclared_Features:Vec<String>,
	/// Descriptor/pairings feature disagreements.
	pub Feature_Mismatches:Vec<String>,
}

/// The typed-derivation seam consumed by the validation harness.
pub trait Provider {
	/// Fact-table inventory from the shared Deriver or the file artifacts.
	fn Facts(&self) -> Result<Fact_Inventory, String>;

	/// Certificate freshness for one registered certificate id and shape.
	fn Certificate(
		&self,
		Id:&str,
		Shape:&str,
	) -> Result<Option<Certificate_Report>, String>;

	/// Profile/feature matrix parity.
	fn Profile_Matrix(&self) -> Result<Option<Matrix_Report>, String>;
}

/// The shared-Deriver-backed provider. One `Machine` per provider so the
/// KnowledgeDce derivation is computed once and served from the machine's
/// memory cache when both the certificate and matrix checks ask for it.
struct Shared_Provider {
	Root:PathBuf,
	Machine:Hosted::Derivation::Machine,
}

fn String_Field(Value:&serde_json::Value, Key:&str) -> Option<String> {
	Value.get(Key).and_then(serde_json::Value::as_str).map(str::to_string)
}

fn Show<'a>(Value:Option<&'a str>) -> &'a str { Value.unwrap_or("undefined") }

fn Fact_Inventory_Of(Root:&Path) -> Result<Fact_Inventory, String> {
	let Registry = Read_Json(
		&Root.join("Element/Maintain/Configuration/Validate/Derivations.json"),
	)?;

	let Facts = Registry
		.get("Facts")
		.ok_or_else(|| String::from("Derivations.json has no Facts section"))?;

	let Directory_Relative = String_Field(Facts, "Directory")
		.unwrap_or_else(|| String::from("Element/Rest/Generated/Fact"));

	let Generator_Relative =
		String_Field(Facts, "Generator").unwrap_or_else(|| {
			String::from(
				"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs",
			)
		});

	let Meta_Name = String_Field(Facts, "Meta")
		.unwrap_or_else(|| String::from("meta.json"));

	let Max_Value_Bytes = Facts
		.get("MaxValueBytes")
		.and_then(serde_json::Value::as_u64)
		.unwrap_or(8 * 1024 * 1024);

	let Directory = Root.join(&Directory_Relative);

	let Generator_Text = Read_Text(&Root.join(&Generator_Relative))?;

	let Expected = Parse::Extract_Fact_Table_Names(&Generator_Text)?;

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

	let Meta_Path = Directory.join(&Meta_Name);

	let (Meta_Ok, Meta_Detail) = match Read_Json(&Meta_Path) {
		Ok(Meta) => {
			let Matched_Ok =
				Meta.get("matched").is_some_and(serde_json::Value::is_array);
			let Scanned_Ok =
				Meta.get("scanned").is_some_and(serde_json::Value::is_number);
			let Skipped_Ok =
				Meta.get("skipped").is_some_and(serde_json::Value::is_number);

			(
				Matched_Ok && Scanned_Ok && Skipped_Ok,
				format!(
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
			)
		},

		Err(Error) => (false, Error),
	};

	let Known:std::collections::BTreeSet<String> =
		Expected.iter().map(|Name| format!("{Name}.json")).collect();

	let Additional:Vec<String> = List_Directory(&Directory)
		.into_iter()
		.filter(|(Name, _, Is_File_Entry)| {
			*Is_File_Entry
				&& Name.ends_with(".json")
				&& Name != &Meta_Name
				&& !Known.contains(Name)
		})
		.map(|(Name, ..)| Name)
		.collect();

	Ok(Fact_Inventory {
		Expected,
		Present,
		Fully_Parsed,
		Missing,
		Malformed,
		Meta_Ok,
		Meta_Detail,
		Additional,
	})
}

fn Check_Certificate_Fact_Keys(
	Root:&Path,
	Machine:&Hosted::Derivation::Machine,
) -> Result<Option<Certificate_Report>, String> {
	let Certificate_Path = Root.join(
		"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
	);

	let Output_Path =
		Root.join("Element/Mountain/Configuration/Generated/Fact/Keys.rs");

	if !Is_File(&Certificate_Path) && !Is_File(&Output_Path) {
		return Ok(None);
	}

	let Outcome = Machine
		.Derive::<crate::Derivation::FactKeys::Domain>(
			&crate::Derivation::FactKeys::Input { Root:Root.to_path_buf() },
		)
		.map_err(|Error| Error.to_string())?;

	let Value = Outcome.Value;

	let mut Problems:Vec<String> = Vec::new();

	match Read_Text(&Output_Path) {
		Ok(Text) if Text == Value.Keys => {},

		Ok(_) => {
			Problems.push(String::from(
				"Keys.rs differs from the fresh derivation; run `Maintain FactKeys`",
			))
		},

		Err(Error) => Problems.push(format!("Keys.rs: {Error}")),
	}

	match Read_Text(&Certificate_Path) {
		Ok(Text) if Text == Value.Certificate => {},

		Ok(_) => Problems.push(String::from(
			"Keys.certificate.json differs from the fresh derivation; run `Maintain FactKeys`",
		)),

		Err(Error) => Problems.push(format!("Keys.certificate.json: {Error}")),
	}

	let Digests_Checked =
		serde_json::from_str::<serde_json::Value>(&Value.Certificate)
			.ok()
			.map(|Certificate| {
				let Inputs = Certificate
					.get("Inputs")
					.and_then(serde_json::Value::as_array)
					.map(|Each| Each.len())
					.unwrap_or(0);

				let Outputs = Certificate
					.get("Outputs")
					.and_then(serde_json::Value::as_array)
					.map(|Each| Each.len())
					.unwrap_or(0);

				Inputs + Outputs
			})
			.unwrap_or(0);

	Ok(Some(Certificate_Report {
		Problems,
		Direct_Inputs:0,
		Glob_Inputs:0,
		Invariants:0,
		Digests_Checked,
	}))
}

fn Check_Certificate_Knowledge_Dce(
	Root:&Path,
	Machine:&Hosted::Derivation::Machine,
) -> Result<Option<Certificate_Report>, String> {
	let Directory = Root.join(".config/land/generated/knowledge-dce");

	let Plan_Path = Directory.join("Plan.json");

	let Certificate_Path = Directory.join("Certificate.json");

	if !Is_File(&Plan_Path) && !Is_File(&Certificate_Path) {
		return Ok(None);
	}

	let Outcome = Machine
		.Derive::<crate::Derivation::KnowledgeDce::Domain>(
			&crate::Derivation::KnowledgeDce::Input { Root:Root.to_path_buf() },
		)
		.map_err(|Error| Error.to_string())?;

	let Value = Outcome.Value;

	let mut Problems:Vec<String> = Vec::new();

	if !Value.Ok {
		Problems
			.push(String::from("KnowledgeDce derivation reported Ok=false"));
	}

	for (Label, Path, Expected_Text, Optional) in [
		("Plan.json", &Plan_Path, &Value.Texts.Plan, false),
		(
			"Certificate.json",
			&Certificate_Path,
			&Value.Texts.Certificate,
			false,
		),
		("State.json", &Directory.join("State.json"), &Value.Texts.State, true),
	] {
		match Read_Text(Path) {
			Ok(Text) if Text == *Expected_Text => {},

			Ok(_) => {
				Problems.push(format!(
					"{Label} differs from the fresh derivation; run `Maintain KnowledgeDce`"
				))
			},

			Err(_) if Optional => {},

			Err(Error) => Problems.push(format!("{Label}: {Error}")),
		}
	}

	for Invariant in &Value.Invariants {
		if !Invariant.Ok {
			Problems.push(format!("{}: {}", Invariant.Id, Invariant.Detail));
		}
	}

	let Plan_Digest = Value
		.Certificate
		.get("Metadata")
		.and_then(|Each| Each.get("PlanDigest"))
		.and_then(serde_json::Value::as_str)
		.unwrap_or("");

	let Plan_Bytes_Digest =
		Hosted::Digest::Bytes::Fn(Value.Texts.Plan.as_bytes());

	if !Plan_Digest.eq_ignore_ascii_case(&Plan_Bytes_Digest) {
		Problems.push(format!(
			"PlanDigest certificate={Plan_Digest} actual={Plan_Bytes_Digest}"
		));
	}

	let Plan_Stage = Value.Stages.iter().find(|Each| Each.Name == "plan");

	if Plan_Stage.map(|Each| Each.Digest.as_str()) != Some(Plan_Digest) {
		Problems
			.push(String::from("plan stage digest differs from PlanDigest"));
	}

	if Value.Certificate.get("Version") != Value.Plan.get("Version") {
		Problems.push(format!(
			"Version certificate={} plan={}",
			Show(
				Value
					.Certificate
					.get("Version")
					.and_then(serde_json::Value::as_str)
			),
			Show(Value.Plan.get("Version").and_then(serde_json::Value::as_str))
		));
	}

	let Inputs = Value
		.Certificate
		.get("Inputs")
		.and_then(serde_json::Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Direct:usize = 0;
	let mut Glob:usize = 0;

	for Row in &Inputs {
		let Relative =
			Row.get("Path").and_then(serde_json::Value::as_str).unwrap_or("");

		let Kind =
			Row.get("Kind").and_then(serde_json::Value::as_str).unwrap_or("");

		if Kind == "Glob" || Relative.contains('*') {
			Glob += 1;

			continue;
		}

		Direct += 1;

		let Path = Root.join(Relative);

		if !Is_File(&Path) {
			Problems.push(format!("Inputs {Relative}: missing"));

			continue;
		}

		let Actual = Sha256_File(&Path).unwrap_or_default();

		let Digest_Text = Row
			.get("Sha256")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string();

		if Actual != Digest_Text.to_lowercase() {
			Problems.push(format!(
				"Inputs {Relative}: certificate {Digest_Text} != actual {Actual}"
			));
		}
	}

	if let Ok(Certificate) =
		Hosted::Certificate::Parse(&Value.Texts.Certificate)
	{
		for Problem in Hosted::Certificate::Verify(&Certificate) {
			Problems.push(format!(
				"certificate {} {}: {}",
				Problem.Code, Problem.Path, Problem.Detail
			));
		}

		for Problem in Hosted::Certificate::Fresh(&Certificate, Root) {
			Problems.push(format!(
				"certificate {} {}: {}",
				Problem.Code, Problem.Path, Problem.Detail
			));
		}
	} else {
		Problems.push(String::from(
			"Certificate.json is not a canonical certificate",
		));
	}

	Ok(Some(Certificate_Report {
		Problems,
		Direct_Inputs:Direct,
		Glob_Inputs:Glob,
		Invariants:Value.Invariants.len(),
		Digests_Checked:Direct,
	}))
}

fn Build_Matrix(
	Root:&Path,
	Plan:&serde_json::Value,
) -> Result<Matrix_Report, String> {
	let Empty = serde_json::Map::new();

	let Profiles = Plan
		.get("Profiles")
		.and_then(serde_json::Value::as_object)
		.unwrap_or(&Empty);

	let Descriptors_Text =
		Read_Text(&Root.join(".config/land/generated/Profile_Descriptors.rs"))?;

	let Descriptors:std::collections::BTreeMap<String, Parse::Descriptor> =
		Parse::Extract_Descriptor_Entries(&Descriptors_Text)?
			.into_iter()
			.map(|Each| (Each.Name.clone(), Each))
			.collect();

	let Plan_Names:Vec<String> = Profiles.keys().cloned().collect();

	let Descriptor_Names:Vec<String> = Descriptors.keys().cloned().collect();

	let Diff = Diff_Sets(&Plan_Names, &Descriptor_Names);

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

		let mut Compare_String =
			|Field:&str, Plan_Key:&str, Generated_Value:Option<&str>| {
				let Plan_Value = String_Field(Plan_Descriptor, Plan_Key);

				if Plan_Value.as_deref() != Generated_Value {
					Descriptor_Findings.push(format!(
						"{Name}: {Field} plan='{}' descriptor='{}'",
						Show(Plan_Value.as_deref()),
						Show(Generated_Value)
					));
				}
			};

		Compare_String("Base", "Base", Generated.Base.as_deref());

		Compare_String(
			"CargoProfile",
			"CargoProfile",
			Generated.Cargo_Profile.as_deref(),
		);

		Compare_String("Preset", "Preset", Generated.Preset.as_deref());

		Compare_String("Shell", "Shell", Generated.Shell.as_deref());

		Compare_String(
			"Workbench",
			"Workbench",
			Generated.Workbench.as_deref(),
		);

		Compare_String(
			"ExtensionHost",
			"ExtensionHost",
			Generated.Extension_Host.as_deref(),
		);

		Compare_String(
			"Transport",
			"Transport",
			Generated.Transport.as_deref(),
		);

		Compare_String(
			"PresetCompile",
			"PresetCompile",
			Generated.Preset_Compile.as_deref(),
		);

		Compare_String(
			"LandRoute",
			"LandRoute",
			Generated.LandRoute.as_deref(),
		);

		Compare_String("Variant", "Variant", Generated.Variant.as_deref());

		Compare_String("Pack", "Pack", Generated.Pack.as_deref());

		Compare_String("Product", "Product", Generated.Product.as_deref());

		Compare_String("Flavor", "Flavor", Generated.Flavor.as_deref());

		Compare_String("Icon", "Icon", Generated.Icon.as_deref());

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

		let Plan_Features = Plan_Descriptor
			.get("Features")
			.and_then(serde_json::Value::as_array)
			.map(|Array| {
				Array
					.iter()
					.filter_map(serde_json::Value::as_str)
					.map(str::to_string)
					.collect::<Vec<String>>()
			})
			.unwrap_or_default();

		if Plan_Features != Generated.Features {
			Descriptor_Findings.push(format!(
				"{Name}: Features plan=[{}] descriptor=[{}]",
				Plan_Features.join(","),
				Generated.Features.join(",")
			));
		}

		let Plan_Route_Features = Plan_Descriptor
			.get("RouteFeatures")
			.and_then(serde_json::Value::as_array)
			.map(|Array| {
				Array
					.iter()
					.filter_map(serde_json::Value::as_str)
					.map(str::to_string)
					.collect::<Vec<String>>()
			})
			.unwrap_or_default();

		if Plan_Route_Features != Generated.Route_Features {
			Descriptor_Findings.push(format!(
				"{Name}: RouteFeatures plan=[{}] descriptor=[{}]",
				Plan_Route_Features.join(","),
				Generated.Route_Features.join(",")
			));
		}
	}

	let Pairings_Text =
		Read_Text(&Root.join(".config/land/generated/pairings.toml"))?;

	let Pairings = Parse::Toml(&Pairings_Text, "pairings.toml")?;

	let Manifest_Text = Read_Text(&Root.join("Element/Mountain/Cargo.toml"))?;

	let Manifest = Parse::Toml(&Manifest_Text, "Element/Mountain/Cargo.toml")?;

	let Declared_Features = Parse::Feature_Table(&Manifest);

	let Rest_Manifest_Text = Read_Text(&Root.join("Element/Rest/Cargo.toml"))?;

	let Rest_Manifest =
		Parse::Toml(&Rest_Manifest_Text, "Element/Rest/Cargo.toml")?;

	let Declared_Rest_Features = Parse::Feature_Table(&Rest_Manifest);

	let Pairs = Pairings
		.get("pair")
		.and_then(toml::Value::as_table)
		.cloned()
		.unwrap_or_default();

	let mut Undeclared_Features:Vec<String> = Vec::new();
	let mut Feature_Mismatches:Vec<String> = Vec::new();

	for (Name, Row) in &Pairs {
		let Features:Vec<String> = Row
			.get("features")
			.and_then(toml::Value::as_str)
			.map(Parse::Split_Csv)
			.unwrap_or_default();

		let Rest_Reactor = Descriptors.get(Name).is_some_and(|Each| {
			Each.Reactor == Some(true)
				&& matches!(Each.Shell.as_deref(), Some("Browser" | "Node"))
		});

		for Feature in &Features {
			if Feature == "RestReactorBuild" {
				if !Rest_Reactor {
					Undeclared_Features.push(format!(
						"{Name}: {Feature} (only Rest-kind -reactor profiles may select it)"
					));
				} else if !Declared_Rest_Features.contains_key(Feature) {
					Undeclared_Features.push(format!(
						"{Name}: {Feature} (not declared in Element/Rest/Cargo.toml)"
					));
				}

				continue;
			}

			if !Declared_Features.contains_key(Feature) {
				Undeclared_Features.push(format!("{Name}: {Feature}"));
			}
		}

		if let Some(Generated) = Descriptors.get(Name) {
			if Generated.Features != Features {
				Feature_Mismatches.push(format!(
					"{Name}: pairings=[{}] descriptor=[{}]",
					Features.join(","),
					Generated.Features.join(",")
				));
			}
		}
	}

	Ok(Matrix_Report {
		Plan_Profiles:Profiles.len(),
		Descriptors:Descriptors.len(),
		Pairings:Pairs.len(),
		Declared_Features:Declared_Features.len(),
		Missing_Profiles:Diff.Missing,
		Extra_Profiles:Diff.Extra,
		Descriptor_Findings,
		Undeclared_Features,
		Feature_Mismatches,
	})
}

impl Provider for Shared_Provider {
	fn Facts(&self) -> Result<Fact_Inventory, String> {
		Fact_Inventory_Of(&self.Root)
	}

	fn Certificate(
		&self,
		Id:&str,
		Shape:&str,
	) -> Result<Option<Certificate_Report>, String> {
		match Shape {
			"FactKeys" => {
				Check_Certificate_Fact_Keys(&self.Root, &self.Machine)
			},

			"KnowledgeDce" => {
				Check_Certificate_Knowledge_Dce(&self.Root, &self.Machine)
			},

			_ => Err(format!("certificate '{Id}': unknown shape '{Shape}'")),
		}
	}

	fn Profile_Matrix(&self) -> Result<Option<Matrix_Report>, String> {
		if !Is_File(
			&self.Root.join(".config/land/generated/knowledge-dce/Plan.json"),
		) {
			return Ok(None);
		}

		let Outcome = self
			.Machine
			.Derive::<crate::Derivation::KnowledgeDce::Domain>(
				&crate::Derivation::KnowledgeDce::Input {
					Root:self.Root.clone(),
				},
			)
			.map_err(|Error| Error.to_string())?;

		Ok(Some(Build_Matrix(&self.Root, &Outcome.Value.Plan)?))
	}
}

/// The shared-Deriver-backed provider.
///
/// Resolves the Land root through `Runtime::Root::Fn::Fn`; returns `None` when
/// the root cannot be resolved so callers keep their file-artifact readers.
pub fn Shared() -> Option<Box<dyn Provider>> {
	let Root = crate::Runtime::Root::Fn::Fn().ok()?;

	Some(Box::new(Shared_Provider {
		Root,
		Machine:Hosted::Derivation::Machine::New(),
	}))
}
