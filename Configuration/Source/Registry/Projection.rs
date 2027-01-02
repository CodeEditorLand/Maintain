//! # Registry::Projection: the typed `DerivedGenerationRegistry` row projection
//!
//! ## Contract
//!
//! - `Rows()`: projects the typed `Registry` tables into
//!   `Store::Derived::Kind::Enum::GenerationRegistry` rows: a `Header` row
//!   (`Schema:Generation_Schema`), `Owner/<Name>`, `Generator/<ID>`,
//!   `Artifact/<ID>`, `Finding/<ID>`, `Overlap/<Path>`,
//!   `EmissionExemption/<Source>:<Pattern>` and
//!   `EmissionBaseline/<Source>:<Pattern>` rows. Every row carries
//!   `Provenance:"Maintain.Registry@Land.Generation/1"` and an empty
//!   `Source_Digest`; `Order` preserves committed ledger order.
//! - `From_Rows(&[Row])`: rebuilds the owned
//!   `Registry::Ledger::RegistryLedgerRow` view from published rows for drift
//!   checks; missing columns decode as empty.
//! - `Publish(Root)`: publishes the rows through `Store::Derived::Publish::Fn`
//!   only when the previous rows differ; answers whether they changed. It is
//!   the `Maintain.Registry.Projection` stage: a current
//!   `Target/Knowledge.redb#DerivedGenerationRegistry` section hits with
//!   `Ok(false)`. On a write-path miss the recorded section object is verified
//!   and restored through `Provenance::Digest::Section::Restore_Stage::Fn` before
//!   the body runs; a miss publishes and records the section bytes through
//!   `Record_With`.
//!
//! ## Limits
//!
//! - A regenerable projection of the typed tables, never a second owner;
//!   Exchange reads these rows because it must not import Maintain.

/// Build the typed `DerivedGenerationRegistry` rows from the registry tables.
pub fn Rows() -> Vec<Store::Derived::Row::DerivedRowType> {
	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	Out.push(Row(
		"Header",
		vec![
			Text("Kind", "Header"),
			Text("Schema", ::GeneratorRegistry::Ledger::Generation::Const),
		],
	));

	for (Order, Value) in ::GeneratorRegistry::Owner::Owners::Fn().iter().enumerate() {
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

	for (Order, Value) in ::GeneratorRegistry::Generator::Generators::Fn().iter().enumerate() {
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
				List("Renderers", Value.Renderers),
				Text("Mechanism", Value.Mechanism.Label()),
				Text("Language", Value.Language.Label()),
			],
		));
	}

	let mut Artifacts: Vec<(u8, &::GeneratorRegistry::Ledger::Ledger_Row::Struct)> = Vec::new();

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Each.Section == ::GeneratorRegistry::Ledger::Section::Enum::Artifacts {
			if let Some(Order) = Each.Artifact_Order {
				Artifacts.push((Order, &Each.Ledger));
			}
		}
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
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
				List("Renderers", Value.Renderers),
				Text("Mechanism", Value.Mechanism.Label()),
				Text("Language", Value.Language.Label()),
			],
		));
	}

	for (Order, Value) in ::GeneratorRegistry::Ledger::Findings::Fn().iter().enumerate() {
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

	for (Order, Value) in ::GeneratorRegistry::Ledger::Overlaps::Fn().iter().enumerate() {
		Out.push(Row(
			&format!("Overlap/{Value}"),
			vec![
				Text("Kind", "Overlap"),
				Unsigned("Order", Order + 1),
				Text("Path", Value),
			],
		));
	}

	for (Order, Value) in
		::GeneratorRegistry::Emission::Emission_Exemptions::Fn().iter().enumerate()
	{
		Out.push(Row(
			&format!(
				"EmissionExemption/{}:{}",
				Value.Source,
				Value.Pattern.Label()
			),
			vec![
				Text("Kind", "EmissionExemption"),
				Unsigned("Order", Order + 1),
				Text("Source", Value.Source),
				Text("Pattern", Value.Pattern.Label()),
				Text("EmissionKind", Value.Kind.Label()),
				Text("Reason", Value.Reason),
				Text("Owner", Value.Owner),
				Text("Task", Value.Task),
			],
		));
	}

	for (Order, Value) in
		::GeneratorRegistry::Emission::Emission_Baselines::Fn().iter().enumerate()
	{
		Out.push(Row(
			&format!(
				"EmissionBaseline/{}:{}",
				Value.Source,
				Value.Pattern.Label()
			),
			vec![
				Text("Kind", "EmissionBaseline"),
				Unsigned("Order", Order + 1),
				Text("Source", Value.Source),
				Text("Pattern", Value.Pattern.Label()),
				Unsigned("Count", Value.Count),
			],
		));
	}

	Out
}

/// Rebuild the generation-ledger view from published rows.
pub fn From_Rows(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> super::Ledger::RegistryLedgerRow {
	let mut Out = super::Ledger::RegistryLedgerRow::default();

	let mut Generators: Vec<(usize, super::Ledger::Row::LedgerRowRow)> =
		Vec::new();

	let mut Artifacts: Vec<(
		usize,
		super::Ledger::Artifact::LedgerArtifactRow,
	)> = Vec::new();

	let mut Owners: Vec<(usize, super::Ledger::Owner::LedgerOwnerRow)> =
		Vec::new();

	let mut Findings: Vec<(usize, super::Ledger::Finding::LedgerFindingRow)> =
		Vec::new();

	let mut Overlaps: Vec<(usize, String)> = Vec::new();

	let mut EmissionExemptions: Vec<(
		usize,
		super::Ledger::Emission_Exemption::LedgerEmissionExemptionRow,
	)> = Vec::new();

	let mut EmissionBaseline: Vec<(
		usize,
		super::Ledger::Emission_Baseline::LedgerEmissionBaselineRow,
	)> = Vec::new();

	for Each in Rows {
		match Each.Column_Text("Kind").as_str() {
			"Header" => Out.Schema = Each.Column_Text("Schema"),

			"Owner" => {
				Owners.push((
					Each.Column_Unsigned("Order"),
					super::Ledger::Owner::LedgerOwnerRow {
						Name: Each.Column_Text("Name"),

						Root: Each.Column_Text("Root"),

						Provides: Each.Column_List("Provides"),
					},
				))
			},

			"Generator" => {
				Generators.push((
					Each.Column_Unsigned("Order"),
					super::Ledger::Row::LedgerRowRow {
						ID: Each.Column_Text("ID"),

						Owner: Each.Column_Text("Owner"),

						Producer: Each.Column_Text("Producer"),

						Source: Each.Column_Text("Source"),

						Version: Each.Column_Text("Version"),

						Schema: Each.Column_Text("Schema"),

						Certificate: Each.Column_Text("Certificate"),

						Regen: Each.Column_Text("Regen"),

						Policy: Each.Column_Text("Policy"),

						CertificatePolicy: Each
							.Column_Text("CertificatePolicy"),

						Status: Each.Column_Text("Status"),

						Model: Each.Column_Text("Model"),

						Inputs: Each.Column_List("Inputs"),

						Outputs: Each.Column_List("Outputs"),

						Renderer: Each.Column_Text("Renderer"),

						Effect: Each.Column_Text("Effect"),

						Gate: Each.Column_Text("Gate"),

						Renderers: Each.Column_List("Renderers"),

						Mechanism: Each.Column_Text("Mechanism"),

						Language: Each.Column_Text("Language"),
					},
				))
			},

			"Artifact" => {
				Artifacts.push((
					Each.Column_Unsigned("Order"),
					super::Ledger::Artifact::LedgerArtifactRow {
						ID: Each.Column_Text("ID"),

						Domain: Each.Column_Text("Domain"),

						Producer: Each.Column_Text("Producer"),

						Source: Each.Column_Text("Source"),

						Version: Each.Column_Text("Version"),

						Schema: Each.Column_Text("Schema"),

						Certificate: Each.Column_Text("Certificate"),

						Inputs: Each.Column_List("Inputs"),

						Outputs: Each.Column_List("Outputs"),

						Regen: Each.Column_Text("Regen"),

						Policy: Each.Column_Text("Policy"),

						CertificatePolicy: Each
							.Column_Text("CertificatePolicy"),

						Gate: Each.Column_Text("Gate"),

						Renderers: Each.Column_List("Renderers"),

						Mechanism: Each.Column_Text("Mechanism"),

						Language: Each.Column_Text("Language"),
					},
				))
			},

			"Finding" => {
				Findings.push((
					Each.Column_Unsigned("Order"),
					super::Ledger::Finding::LedgerFindingRow {
						ID: Each.Column_Text("ID"),

						Mode: Each.Column_Text("Mode"),

						Detail: Each.Column_Text("Detail"),

						Writers: Each.Column_List("Writers"),
					},
				))
			},

			"Overlap" => {
				Overlaps.push((
					Each.Column_Unsigned("Order"),
					Each.Column_Text("Path"),
				))
			},

			"EmissionExemption" => EmissionExemptions.push((
				Each.Column_Unsigned("Order"),
				super::Ledger::Emission_Exemption::LedgerEmissionExemptionRow {
					Source: Each.Column_Text("Source"),

					Pattern: Each.Column_Text("Pattern"),

					Kind: Each.Column_Text("EmissionKind"),

					Reason: Each.Column_Text("Reason"),

					Owner: Each.Column_Text("Owner"),

					Task: Each.Column_Text("Task"),
				},
			)),

			"EmissionBaseline" => EmissionBaseline.push((
				Each.Column_Unsigned("Order"),
				super::Ledger::Emission_Baseline::LedgerEmissionBaselineRow {
					Source: Each.Column_Text("Source"),

					Pattern: Each.Column_Text("Pattern"),

					Count: Each.Column_Unsigned("Count"),
				},
			)),

			_ => {},
		}
	}

	Generators.sort_by_key(|(Order, _)| *Order);

	Artifacts.sort_by_key(|(Order, _)| *Order);

	Owners.sort_by_key(|(Order, _)| *Order);

	Findings.sort_by_key(|(Order, _)| *Order);

	Overlaps.sort_by_key(|(Order, _)| *Order);

	EmissionExemptions.sort_by_key(|(Order, _)| *Order);

	EmissionBaseline.sort_by_key(|(Order, _)| *Order);

	Out.Overlaps = Overlaps.into_iter().map(|(_, Value)| Value).collect();

	Out.EmissionExemptions =
		EmissionExemptions.into_iter().map(|(_, Value)| Value).collect();

	Out.EmissionBaseline =
		EmissionBaseline.into_iter().map(|(_, Value)| Value).collect();

	Out.Owners = Owners.into_iter().map(|(_, Value)| Value).collect();

	Out.Findings = Findings.into_iter().map(|(_, Value)| Value).collect();

	Out.Generators = Generators.into_iter().map(|(_, Value)| Value).collect();

	Out.Artifacts = Artifacts.into_iter().map(|(_, Value)| Value).collect();

	Out
}

/// Publish the typed registry rows to `Target/Knowledge.redb`; answer whether
/// they changed.
pub fn Publish(Root: &Path) -> Result<bool, String> {
	Hosted::Scan::Cache::Bind(Root);

	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Store_Path =
				Root.join(Common::Profile::Layout::Build::StoreFile::Const);

			let mut New = Rows();

			// `Derived::Read` returns rows sorted by key; sort the fresh rows
			// the same way so the changed answer compares equal on an
			// unchanged registry.
			New.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

			let Input_Digest = ::Generator::Stage::Digest_Derived_Rows(&New);

			let Generation_Selector =
				Common::Profile::Layout::Build::StoreFile::Derived_Selector(
					Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
				);

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-registry-projection",
				"publish",
				&format!(
					"Maintain.Registry.Projection@{}",
					::GeneratorRegistry::Ledger::Generation::Const
				),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
					("stage", "maintain-registry-projection"),
					("section", Generation_Selector.as_str()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Decision = Hosted::Stage::Cache::Probe_Restore_With(
				&Manager,
				Root,
				&Identity,
				|Outputs| {
					::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
						Root, Outputs,
					)
				},
				|Output, Bytes| {
					::Generator::Provenance::Digest::Section::Restore_Stage::Fn(
						Root, Output, Bytes,
					)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(false),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Some(Input_Digest),
					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Previous = match Store_Path.is_file() {
				true => Store::Derived::Read::Fn(
					&Store_Path,
					Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
				)
				.ok(),

				false => None,
			};

			let Changed = Previous.as_deref() != Some(New.as_slice());

			if let Some(Parent) = Store_Path.parent() {
				if let Err(Why) = std::fs::create_dir_all(Parent) {
					return (
						Err(format!(
							"create derived store directory {}: {Why}",
							Parent.display()
						)),
						Cache,
						Hosted::Stage::Why_Rebuilt::Unknown,
						Some(Input_Digest),
						None,
					);
				}
			}

			let Outcome =
				Store::Derived::Publish::Fn(&Store_Path, &New).map(|_| Changed);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				let Generation_Selector =
					Common::Profile::Layout::Build::StoreFile::Derived_Selector(
						Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
					);

				let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
					Root,
					&[Generation_Selector.as_str()],
				);

				let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Registry.Projection",
					&Identity,
					&Digest,
					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record_With(
					&Manager,
					Root,
					&Identity,
					&Marker,
					|Output| {
						::Generator::Provenance::Digest::Section::Read_Stage::Fn(
							Root, Output,
						)
					},
				);

				Output_Digest = Some(Digest);
			}

			(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Changed) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Changed);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.Registry.Projection",
		"Element/Maintain/Configuration/Source/Registry/Projection.rs",
		Measured,
		Detail,
	);

	if Outcome.is_ok() {
		let _ = Hosted::Scan::Cache::Collect_After_Write(Root);
	}

	Outcome
}

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	)
}

fn Unsigned(Name: &str, Value: usize) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	)
}

fn List(
	Name: &str,

	Values: &[&'static str],
) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::TextList(
			Values.iter().map(|Each| (*Each).to_string()).collect(),
		),
	)
}

fn Row(
	Key: &str,

	Values: Vec<Store::Derived::Column::DerivedColumn>,
) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,

		Key: Key.to_string(),

		Values,

		Provenance: String::from("Maintain.Registry@Land.Generation/1"),

		Source_Digest: String::new(),
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	struct Temp {
		Root: std::path::PathBuf,
	}

	impl Temp {
		fn Create(Label: &str) -> Self {
			static NEXT: std::sync::atomic::AtomicUsize =
				std::sync::atomic::AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-registry-projection-cache-{Label}-{}-{}",
				std::process::id(),
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(Root.join("Target"))
				.expect("create temporary root");

			Temp { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	#[test]
	fn PublishRestoresSectionObjectAndRepublishesOnCorruptObject() {
		let Temp = Temp::Create("restore");

		let Workspace = Temp.Root.join("Workspace");

		let First = Workspace.join("First");

		let Second = Workspace.join("Second");

		std::fs::create_dir_all(&First).expect("first root");

		std::fs::create_dir_all(&Second).expect("second root");

		std::fs::create_dir_all(First.join("Target")).expect("first target");

		std::fs::create_dir_all(Second.join("Target")).expect("second target");

		std::fs::write(
			Workspace.join("Cargo.toml"),
			"[workspace]\nmembers = []\n",
		)
		.expect("workspace manifest");

		let Store =
			First.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Second_Store =
			Second.join(Common::Profile::Layout::Build::StoreFile::Const);

		let mut Expected = Rows();

		Expected.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

		assert!(Publish(&First).expect("cold publish"));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			)
			.expect("cold rows"),
			Expected
		);

		// A second worktree root shares the cache root and has no section rows:
		// Publish verifies and restores the recorded object, then reports no
		// change.
		assert!(!Publish(&Second).expect("cross-root restored publish"));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Second_Store,
				Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			)
			.expect("cross-root restored rows"),
			Expected
		);

		// Clearing the section: Publish restores the verified object and
		// reports no change.
		Store::Derived::Replace::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			&[],
		)
		.expect("clear rows");

		assert!(!Publish(&First).expect("restored publish"));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			)
			.expect("restored rows"),
			Expected
		);

		// A corrupt section object refuses the restore; the body republishes
		// the rows and heals the object.
		let Manager = Hosted::Stage::Cache::Manager_Of(&First);

		let Entry = Manager
			.Entries()
			.into_iter()
			.find(|Each| {
				Each.Namespace == "maintain-registry-projection"
					&& Each.Name == "publish"
			})
			.expect("projection marker entry");

		let Marker: Hosted::Stage::Cache::Marker =
			serde_json::from_value(Entry.Payload).expect("marker payload");

		let Object = Hosted::Stage::Cache::Object_Path(
			&Manager,
			&Marker.Outputs[0].Digest,
		)
		.expect("section object path");

		std::fs::write(&Object, b"poisoned").expect("corrupt section object");

		Store::Derived::Replace::Fn(
			&Store,
			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			&[],
		)
		.expect("clear rows again");

		assert!(Publish(&First).expect("republished"));

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store,
				Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
			)
			.expect("republished rows"),
			Expected
		);
	}
}

use std::path::Path;
