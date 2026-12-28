//! # Derivation::Catalog: the one registry of shared compile-time domains
//!
//! ## Contract
//!
//! - `Entry { ID, Version, Description, Run }`: one registered domain; `Run`
//!   derives it through the caller's `Machine` at a repository root and returns
//!   its typed `Certificate` (key, predecessors and findings).
//! - `All()`: every domain adapter wired into Maintain: FactKeys, KnowledgeDCE,
//!   ServiceGraph, FeatureMatrix, Store.Freeze.Platform, TauriSurface,
//!   BuildConfig, NLS, Provenance, RestFacts, ContributionGraph, Conformance,
//!   LanguageAssociations, AssetTables, DTO, ReactorDescriptors, TestBuild and
//!   DecisionPolicy (plus every later registered domain; the test in
//!   `Test/Derivation/Registration.rs` pins CLI/ledger/gate registration).
//!   `IDs()` and `JSON()` expose the canonical generator list for provenance,
//!   generation-ledger and validator consumers.
//! - `Entry.Ledger`: every row carries its generation-ledger projection (the
//!   one `Artifacts[]` row in `Element/Maintain/Model/Generation.json` that
//!   owns the domain's artifacts and provenance columns; a scanned generator
//!   that gained a typed catalog domain projects to its existing `Generators[]`
//!   row instead). `Ledger_JSON()` renders the canonical projection;
//!   `Ledger_Findings(Root)` compares it with the authored ledger and reports a
//!   missing, duplicate or drifted row per domain and field. `Gate::Derivation`
//!   and `Maintain Validate --Only derivations` call it, so the ledger can
//!   never silently drift from the catalog and validators never keep a second
//!   certificate or generator table.
//! - `Validate()`: checks the registry itself for empty or duplicate ids, empty
//!   versions/descriptions and non-canonical ids; the gate/validator calls this
//!   so an unregistered or shadowed domain is reported instead of silently
//!   ignored.
//! - `Run_All(Machine, Root)`: derive every registered domain with one shared
//!   machine, returning each id with its certificate or error.
//! - `Emit` on every row materializes that domain's artifacts through
//!   `Machine::Emit` (write-if-changed, atomic); `Check` derives and compares
//!   the rendered artifacts with disk without writing. `Emit_All` / `Check_All`
//!   run every row, `Emit_One` / `Check_One` / `Find` select by id. Domains
//!   without artifacts (`ServiceGraph`, `BuildConfig`, `NLS`, `RestFacts`,
//!   `ReactorDescriptors`) emit and check an empty artifact list; the
//!   build-only `Store.Freeze.Platform` and `Maintain.TestBuildContract`
//!   certificates are emitted on request but not expected in the repository, so
//!   their catalog `Check` is a no-op.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (for example NLS locale
//!   overrides) are registered with their default options; callers that need
//!   other inputs call `Machine::Derive::<Domain>` directly.
//! - Registry validation is structural (ids/versions), not a proof that every
//!   `impl Domain` in the tree is listed; the test in
//!   `Test/Derivation/Machine.rs` pins the expected id set.
//! - The generation ledger is authored JSON rather than emitted from this
//!   catalog: the catalog row is the canonical source and `Ledger_Findings`
//!   enforces exact correspondence. When a domain's artifacts, producer,
//!   schema, regen command or policy change, update `Entry.Ledger` and the
//!   ledger row together, then regenerate `Model/Provenance.json`.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Certificate,
	Domain as _,
	Emitted,
	Error,
	Finding,
	Machine,
	Severity,
};

/// Schema tag of the catalog registry projection.
pub const Schema:&str = "Land.DerivationCatalog/1";

/// The generation-ledger row (`Artifacts[]`, or `Generators[]` for a scanned
/// generator that gained a typed catalog domain, in
/// `Element/Maintain/Model/Generation.json`) that one catalog domain projects
/// to.
///
/// The ledger stays authored JSON, not a second registry: `Ledger_Findings`
/// enforces that every registered domain has exactly one `Artifacts` row and
/// that every projected column (producer, source, schema, certificate, inputs,
/// outputs, regen, policy, gate) matches this catalog. Change the catalog row
/// and mirror it in the ledger; the derivation gate reports any drift by
/// domain id and field.
#[derive(Clone, Copy)]
pub struct Ledger_Row {
	/// Ledger row id (`Artifacts[].ID`).
	pub ID:&'static str,

	/// Owning domain label (`Maintain`, `Store`, ...).
	pub Domain:&'static str,

	/// Provenance producer named by the artifact banner and certificate.
	pub Producer:&'static str,

	/// Generator/domain source relative to the Land root.
	pub Source:&'static str,

	/// Generator version recorded in the ledger.
	pub Version:&'static str,

	/// Output schema or certificate tag owned by this family.
	pub Schema:&'static str,

	/// Independent canonical certificate path, or empty when none is emitted.
	pub Certificate:&'static str,

	/// Source-of-truth inputs: repository-relative files, directories or
	/// globs.
	pub Inputs:&'static [&'static str],

	/// Generated outputs: a path, a directory or a `path#Section` slice.
	pub Outputs:&'static [&'static str],

	/// Exact command that regenerates the outputs (or re-runs the validator).
	pub Regen:&'static str,

	/// Commit policy implied by `Outputs`: `CheckedIn`, `BuildOnly`,
	/// `Mixed`, or `DirectiveOnly` when no artifact is emitted.
	pub Policy:&'static str,

	/// Gate or validator that owns semantic freshness.
	pub Gate:&'static str,
}

/// One registered derivation domain.
#[derive(Clone, Copy)]
pub struct Entry {
	pub ID:&'static str,

	pub Version:&'static str,

	pub Description:&'static str,

	/// Generation-ledger projection of this domain (the one `Artifacts[]` row
	/// the ledger must carry).
	pub Ledger:Ledger_Row,

	pub Run:fn(&Machine, &Path) -> Result<Certificate, Error>,

	/// Derive and write the domain's artifacts write-if-changed.
	pub Emit:fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	/// Derive and report every stale or missing artifact path; writes nothing.
	pub Check:fn(&Machine, &Path) -> Result<Vec<String>, Error>,
}

/// Process-wide shared machine so memoization and stats survive convenience
/// calls. It carries the `Facts::Prelude` so every catalog derivation checks
/// and auto-regenerates Rest facts before its fingerprint; callers with custom
/// stores or preludes construct their own `Machine`.
///
/// With `LAND_DERIVER_CACHE=auto` the shared machine also carries a persistent
/// `Hosted::Derivation::FileStore` at `<cache root>/store` (the same root the
/// incremental fingerprint and digest cache resolves from
/// `LAND_DERIVER_CACHE_DIR`): a domain whose base key already has a stored
/// typed output returns that value without recomputing, and `Emit`/`Check`
/// still render and compare every artifact from it. `off` (the default) and
/// `verify` keep the memory-only machine: `verify` recomputes the domain and
/// audits the fingerprint/digest cache, while `off` reads no cache at all.
pub fn Shared_Machine() -> &'static Machine {
	static SHARED:std::sync::OnceLock<Machine> = std::sync::OnceLock::new();

	SHARED.get_or_init(|| {
		use Hosted::Derivation::Incremental::{Mode, Policy};

		let Prelude:std::sync::Arc<dyn Hosted::Derivation::Prelude> =
			std::sync::Arc::new(crate::Facts::Prelude::Prelude);

		let Policy = Policy::From_Env();

		match (Policy.Mode, Policy.Root) {
			(Mode::Auto, Some(Root)) => {
				let Store:std::sync::Arc<dyn Hosted::Derivation::Store> =
					std::sync::Arc::new(Hosted::Derivation::FileStore::New(
						Root.join("store"),
					));

				Machine::With_Prelude_And_Store(Prelude, Store)
			},

			_ => Machine::With_Prelude(Prelude),
		}
	})
}

/// Every registered domain id in catalog order.
pub fn IDs() -> Vec<&'static str> { All().iter().map(|Each| Each.ID).collect() }

/// Machine-readable registry projection: the canonical generator list for
/// provenance, generation-ledger and validation consumers that previously
/// kept their own hand-maintained generator tables.
pub fn JSON() -> serde_json::Value {
	serde_json::json!({
		"Generators":All()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"ID":Each.ID,
				"Ledger":Ledger_Value(&Each.Ledger),
				"Version":Each.Version,
			}))
			.collect::<Vec<_>>(),
		"Schema":Schema,
	})
}

fn Strings(Values:&[&'static str]) -> Vec<serde_json::Value> {
	Values
		.iter()
		.map(|Each| serde_json::Value::String((*Each).to_string()))
		.collect()
}

/// Render one ledger row with the `Artifacts[]` column names.
pub fn Ledger_Value(Row:&Ledger_Row) -> serde_json::Value {
	serde_json::json!({
		"Certificate":Row.Certificate,
		"Domain":Row.Domain,
		"Gate":Row.Gate,
		"ID":Row.ID,
		"Inputs":Strings(Row.Inputs),
		"Outputs":Strings(Row.Outputs),
		"Policy":Row.Policy,
		"Producer":Row.Producer,
		"Regen":Row.Regen,
		"Schema":Row.Schema,
		"Source":Row.Source,
		"Version":Row.Version,
	})
}

/// The canonical ledger projection: one `Artifacts[]` row per registered
/// domain in catalog order. Catalog-owned rows of
/// `Element/Maintain/Model/Generation.json` are mirrored from this value;
/// `Ledger_Findings` enforces the correspondence.
pub fn Ledger_JSON() -> serde_json::Value {
	serde_json::json!({
		"Artifacts":All()
			.iter()
			.map(|Each| Ledger_Value(&Each.Ledger))
			.collect::<Vec<_>>(),
		"Schema":Schema,
	})
}

fn JSON_String(Value:&serde_json::Value, Key:&str) -> String {
	Value.get(Key).and_then(serde_json::Value::as_str).unwrap_or("").to_string()
}

fn JSON_Strings(Value:&serde_json::Value, Key:&str) -> Vec<String> {
	Value
		.get(Key)
		.and_then(serde_json::Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.filter_map(serde_json::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

/// Compare the catalog's ledger projection with the `Generators` and
/// `Artifacts` rows of `Element/Maintain/Model/Generation.json`. Every
/// registered domain must have exactly one ledger row (a `Generators` row for
/// a scanned generator, otherwise an `Artifacts` row; `Owner` plays the
/// `Domain` column there) and every projected column must match; findings name
/// the domain id, the ledger row and the differing field. Read-only.
pub fn Ledger_Findings(Root:&Path) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let Ledger_Path = Root.join(crate::Provenance::Contract::Ledger_Relative);

	let Text = match std::fs::read_to_string(&Ledger_Path) {
		Ok(Text) => Text,

		Err(Why) => {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"LedgerUnreadable",
				format!("{}: {Why}", Ledger_Path.display()),
				None,
			));

			return Findings;
		},
	};

	let Ledger:serde_json::Value = match serde_json::from_str(&Text) {
		Ok(Value) => Value,

		Err(Why) => {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"LedgerMalformed",
				format!("{}: {Why}", Ledger_Path.display()),
				None,
			));

			return Findings;
		},
	};

	let mut Rows:Vec<&serde_json::Value> = Vec::new();

	for Section in ["Generators", "Artifacts"] {
		if let Some(Array) =
			Ledger.get(Section).and_then(serde_json::Value::as_array)
		{
			Rows.extend(Array.iter());
		}
	}

	if Rows.is_empty() {
		Findings.push(Finding::New(
			"Derivation.Catalog",
			Severity::Error,
			"LedgerArtifactsMissing",
			String::from(
				"generation ledger has no Generators or Artifacts rows",
			),
			None,
		));

		return Findings;
	}

	for Each in All() {
		let Row = Each.Ledger;

		let Matches:Vec<&serde_json::Value> = Rows
			.iter()
			.copied()
			.filter(|Value| {
				Value.get("ID").and_then(serde_json::Value::as_str)
					== Some(Row.ID)
			})
			.collect();

		if Matches.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"LedgerRowMissing",
				format!(
					"generation ledger Generators/Artifacts has no row for \
					 catalog domain `{}` (ledger id `{}`)",
					Each.ID, Row.ID
				),
				Some(Each.ID),
			));

			continue;
		}

		if Matches.len() > 1 {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"LedgerRowDuplicate",
				format!(
					"generation ledger declares `{}` {} times; \
					 catalog domain `{}` requires exactly one row",
					Row.ID,
					Matches.len(),
					Each.ID
				),
				Some(Each.ID),
			));

			continue;
		}

		let Recorded = Matches[0];

		for (Field, Expected) in [
			("ID", Row.ID),
			("Domain", Row.Domain),
			("Producer", Row.Producer),
			("Source", Row.Source),
			("Version", Row.Version),
			("Schema", Row.Schema),
			("Certificate", Row.Certificate),
			("Regen", Row.Regen),
			("Policy", Row.Policy),
			("Gate", Row.Gate),
		] {
			let Actual = match Field {
				"Domain" => {
					let Recorded_Domain = JSON_String(Recorded, "Domain");

					match Recorded_Domain.is_empty() {
						true => JSON_String(Recorded, "Owner"),

						false => Recorded_Domain,
					}
				},

				_ => JSON_String(Recorded, Field),
			};

			if Actual != Expected {
				Findings.push(Finding::New(
					"Derivation.Catalog",
					Severity::Error,
					"LedgerRowDrift",
					format!(
						"artifact row `{}` field `{Field}`: catalog `{Expected}` \
						 != ledger `{Actual}`",
						Row.ID
					),
					Some(Each.ID),
				));
			}
		}

		for (Field, Expected) in
			[("Inputs", Row.Inputs), ("Outputs", Row.Outputs)]
		{
			let Expected_Strings:Vec<String> =
				Expected.iter().map(|Each| (*Each).to_string()).collect();

			let Actual = JSON_Strings(Recorded, Field);

			if Actual != Expected_Strings {
				Findings.push(Finding::New(
					"Derivation.Catalog",
					Severity::Error,
					"LedgerRowDrift",
					format!(
						"artifact row `{}` field `{Field}`: catalog [{}] != ledger [{}]",
						Row.ID,
						Expected_Strings.join(", "),
						Actual.join(", ")
					),
					Some(Each.ID),
				));
			}
		}
	}

	Findings
}

fn Run_FactKeys(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::FactKeys::Domain>(
		&crate::Derivation::FactKeys::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_KnowledgeDCE(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::KnowledgeDCE::Domain>(
		&crate::Derivation::KnowledgeDCE::Input::New(Root.to_path_buf()),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_ServiceGraph(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::ServiceGraph::Domain>(
		&crate::Derivation::ServiceGraph::Input {
			Root:Root.to_path_buf(),
			Options:crate::ServiceGraph::Options::Struct::default(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureMatrix(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureMatrix::Derive::Domain>(
		&crate::FeatureMatrix::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureCore(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureCore::Derive::Domain>(
		&crate::FeatureCore::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureConformance(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureConformance::Derive::Domain>(
		&crate::FeatureConformance::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_PlatformFreeze(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<Store::Build::Freeze::Platform::Derivation::PlatformFreeze>(
		&Store::Build::Freeze::Platform::Derivation::Input {
			Root:Root.to_path_buf(),
			Variant:"default".to_string(),
			Env:std::collections::BTreeMap::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_TauriSurface(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::TauriSurfaceDomain>(
		&crate::Tools::Derive::TauriSurfaceInput { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_BuildConfig(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::BuildConfigDomain>(
		&crate::Tools::Derive::BuildConfigInput { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_NLS(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::NLSDomain>(
		&crate::Tools::Derive::NLSInput {
			Root:Root.to_path_buf(),
			Locale:None,
			Directories:Vec::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_Provenance(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Provenance::Domain::Domain>(
		&crate::Provenance::Domain::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_RestFacts(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::RestFacts::Domain>(
		&crate::Derivation::RestFacts::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_ContributionGraph(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::ContributionGraph::Derive::Domain>(
		&crate::ContributionGraph::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_LanguageAssociations(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<crate::LanguageAssociations::Derive::Domain>(
			&crate::LanguageAssociations::Derive::Input::New(Root),
		)?;

	Ok(Outcome.Certificate)
}

fn Run_AssetTables(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::AssetTables::Derive::Domain>(
		&crate::AssetTables::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_CommandWire(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::CommandWire::Derive::Domain>(
		&crate::CommandWire::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_Conformance(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::Conformance::Domain>(
		&crate::Derivation::Conformance::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_DecisionPolicy(
	Machine:&Machine,
	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::DecisionPolicy::Derive::Domain>(
		&crate::DecisionPolicy::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_StateAuthority(
	Machine:&Machine,
	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::StateAuthority::Domain>(
		&crate::StateAuthority::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_TestBuildContract(
	Machine:&Machine,

	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::TestBuild::Domain>(
		&crate::Derivation::TestBuild::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

/// Shared emit body: write-if-changed through the engine, returning the
/// per-artifact report.
fn Emit_Domain<D:Hosted::Derivation::Domain>(
	Machine:&Machine,

	Input:&D::Input,
) -> Result<Vec<Emitted>, Error> {
	Ok(Machine.Emit::<D>(Input)?.Emitted)
}

/// Shared check body: compare the rendered artifacts with disk without
/// writing and name every stale or missing path.
fn Check_Domain<D:Hosted::Derivation::Domain>(
	Machine:&Machine,

	Input:&D::Input,
) -> Result<Vec<String>, Error> {
	Ok(Machine
		.Check::<D>(Input)?
		.into_iter()
		.filter(|Each| Each.Changed)
		.map(|Each| format!("{}: stale or missing", Each.Path.display()))
		.collect())
}

/// Every domain adapter currently wired into the shared engine.
pub fn All() -> Vec<Entry> {
	vec![
		Entry {
			ID:crate::Derivation::FactKeys::Domain::ID,

			Version:crate::Derivation::FactKeys::Domain::VERSION,

			Description:"Derived SCM and language-feature key tables plus certificate",

			Ledger:Ledger_Row {
				ID:"Maintain.Derive.FactKeys",

				Domain:"Maintain",

				Producer:"Maintain FactKeys",

				Source:"Element/Maintain/Configuration/Source/Derive/FactKeys/Compute.rs",

				Version:"1.0.0",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",

				Inputs:&[
					"Element/Rest/Generated/Fact/vscode-protocol.json",

					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",

					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FactKeys",

				Policy:"CheckedIn",

				Gate:"fact-keys",
			},

			Run:Run_FactKeys,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::FactKeys::Domain>(
					Machine,

					&crate::Derivation::FactKeys::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::FactKeys::Domain>(
					Machine,

					&crate::Derivation::FactKeys::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::Derivation::KnowledgeDCE::Domain::ID,

			Version:crate::Derivation::KnowledgeDCE::Domain::VERSION,

			Description:"Knowledge-driven per-profile/overlay DCE plan, certificate and dispatch helper",

			Ledger:Ledger_Row {
				ID:"Maintain.KnowledgeDCE",

				Domain:"Maintain",

				Producer:"Maintain KnowledgeDCE",

				Source:"Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",

				Version:"5.0.0",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/knowledge-dce/Certificate.json",

				Inputs:&[
					".config/land/generated/Profile_Descriptors.rs",

					".config/land/generated/profiles",

					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",

					"Element/Rest/Generated/Fact",

					"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",

					"Element/Wind/Source/IPC/Channel.ts",

					"Element/Wind/Source/IPC/ChannelRouteMap.ts",

					"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts",

					"Element/Wind/Source/Shim/Type/ShimLevel.ts",

					"Element/Wind/Source/Utility/Tier.ts",
				],

				Outputs:&[
					".config/land/generated/knowledge-dce/Plan.json",

					".config/land/generated/knowledge-dce/Certificate.json",

					".config/land/generated/knowledge-dce/State.json",

					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
				],

				Regen:"cargo run -q -p Maintain -- KnowledgeDCE",

				Policy:"CheckedIn",

				Gate:"knowledge-dce",
			},

			Run:Run_KnowledgeDCE,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
					Machine,

					&crate::Derivation::KnowledgeDCE::Input::New(
						Root.to_path_buf(),
					),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
					Machine,

					&crate::Derivation::KnowledgeDCE::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},

		Entry {
			ID:crate::Derivation::ServiceGraph::Domain::ID,

			Version:crate::Derivation::ServiceGraph::Domain::VERSION,

			Description:"Static workbench DI, service bag and Tauri state graph",

			Ledger:Ledger_Row {
				ID:"Maintain.ServiceGraph",

				Domain:"Maintain",

				Producer:"Maintain ServiceGraph",

				Source:"Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Dependency/Microsoft/Dependency/Editor/src",

					"Element/Sky/Source",

					"Element/Wind/Source",

					"Element/Mountain/Configuration/Source",

					"Element/Rest/Generated/Fact",
				],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- ServiceGraph",

				Policy:"DirectiveOnly",

				Gate:"ServiceGraphGate",
			},

			Run:Run_ServiceGraph,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Machine,

					&crate::Derivation::ServiceGraph::Input {
						Root:Root.to_path_buf(),

						Options:crate::ServiceGraph::Options::Struct::default(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Machine,

					&crate::Derivation::ServiceGraph::Input {
						Root:Root.to_path_buf(),

						Options:crate::ServiceGraph::Options::Struct::default(),
					},
				)
			},
		},

		Entry {
			ID:crate::FeatureMatrix::Derive::Domain::ID,

			Version:crate::FeatureMatrix::Derive::Domain::VERSION,

			Description:"Feature/build-flag x VS Code knowledge matrix and certificate",

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureMatrix",

				Domain:"Maintain",

				Producer:"Maintain FeatureMatrix",

				Source:"Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",

				Version:"1.0.0",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-matrix/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					"Element/Maintain/Configuration/Source/Codegen/Output/Tier/Table/Capabilities.rs",

					"Element/Maintain/Configuration/Source/Codegen/Output/Tier/CargoFeatures.rs",

					".config/land/generated/profiles",

					"Element/Rest/Generated/Fact",
				],

				Outputs:&[
					".config/land/generated/feature-matrix/FeatureMatrix.json",

					".config/land/generated/feature-matrix/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FeatureMatrix",

				Policy:"CheckedIn",

				Gate:"FeatureMatrixCheck",
			},

			Run:Run_FeatureMatrix,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Machine,

					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Machine,

					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::FeatureCore::Derive::Domain::ID,

			Version:crate::FeatureCore::Derive::Domain::VERSION,

			Description:"Unified feature core: canonical feature/capability registry, per-profile feature snapshots and generated runtime table/defines",

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureCore",

				Domain:"Maintain",

				Producer:"Maintain FeatureCore",

				Source:"Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",

				Version:"feature-core/1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-core/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					"Element/Rest/Cargo.toml",

					"Element/Maintain/Cargo.toml",

					"Element/Air/Cargo.toml",

					".config/land/generated/profiles",

					"Element/Maintain/Configuration/Source/FeatureCore",
				],

				Outputs:&[
					".config/land/generated/feature-core/FeatureCore.json",

					".config/land/generated/feature-core/Certificate.json",

					".config/land/generated/feature-core/profiles",

					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",

					"Element/Sky/Source/Generated/FeatureCore/Defines.ts",
				],

				Regen:"cargo run -q -p Maintain -- FeatureCore",

				Policy:"CheckedIn",

				Gate:"FeatureCoreCheck",
			},

			Run:Run_FeatureCore,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::FeatureCore::Derive::Domain>(
					Machine,

					&crate::FeatureCore::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureCore::Derive::Domain>(
					Machine,

					&crate::FeatureCore::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::FeatureConformance::Derive::Domain::ID,

			Version:crate::FeatureConformance::Derive::Domain::VERSION,

			Description:"Feature x strategy x flavor conformance matrix: 96 profiles across Legacy/Reactor x 8 flavors, omission policy, parity, behavior-loss baseline and fork gate",

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureConformance",

				Domain:"Maintain",

				Producer:"Maintain FeatureConformance",

				Source:"Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",

				Version:"feature-conformance/1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-conformance/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					"Element/Mountain/Cargo.toml",

					"Element/Rest/Cargo.toml",

					"Element/Maintain/Cargo.toml",

					"Element/Air/Cargo.toml",

					".config/land/generated/profiles",

					"Element/Maintain/Configuration/Source/FeatureCore",

					"Element/Maintain/Configuration/Source/FeatureConformance",

					"Element/Maintain/Configuration/FeatureConformance/Baseline.json",
				],

				Outputs:&[
					".config/land/generated/feature-conformance/ConformanceMatrix.json",

					".config/land/generated/feature-conformance/Report.md",

					".config/land/generated/feature-conformance/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FeatureConformance",

				Policy:"CheckedIn",

				Gate:"FeatureConformanceGate",
			},

			Run:Run_FeatureConformance,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::FeatureConformance::Derive::Domain>(
					Machine,

					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureConformance::Derive::Domain>(
					Machine,

					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:Store::Build::Freeze::Platform::Derivation::ID,

			Version:Store::Build::Freeze::Platform::Derivation::VERSION,

			Description:"Platform flag freeze for the build target and resolved environment",

			Ledger:Ledger_Row {
				ID:"Store.Freeze.Platform",

				Domain:"Store",

				Producer:"Store.Build.Freeze.Platform",

				Source:"Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/platform-freeze/Certificate.json",

				Inputs:&["Dependency/Microsoft/Dependency/Editor/src/vs/base/common/platform.ts"],

				Outputs:&[".config/land/generated/platform-freeze/Certificate.json"],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Store.Freeze.Platform",

				Policy:"BuildOnly",

				Gate:"DerivationCatalogCheck",
			},

			Run:Run_PlatformFreeze,

			Emit:|Machine, Root| {
				Emit_Domain::<Store::Build::Freeze::Platform::Derivation::PlatformFreeze>(
					Machine,

					&Store::Build::Freeze::Platform::Derivation::Input {
						Root:Root.to_path_buf(),

						Variant:"default".to_string(),

						Env:std::collections::BTreeMap::new(),
					},
				)
			},

			// Build-only artifact: the certificate is emitted per build
			// target/variant, so the generic repository freshness check has
			// nothing committed to compare against. `Machine::Check` still
			// works when a caller holds a concrete input.
			Check:|_Machine, _Root| Ok(Vec::new()),
		},

		Entry {
			ID:crate::Tools::Derive::TauriSurfaceDomain::ID,

			Version:crate::Tools::Derive::TauriSurfaceDomain::VERSION,

			Description:"Tauri command/ACL/CSP/MIME surface, aggregate default artifacts and per-profile least-privilege capability/permission/CSP projection",

			Ledger:Ledger_Row {
				ID:"Maintain.Tools.TauriSurface",

				Domain:"Maintain",

				Producer:"Maintain Tools TauriSurface",

				Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

				Version:"1.0.0",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

				Inputs:&[
					"Element/Mountain/Configuration/TauriSecurity.json",

					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs",

					"Element/Mountain/tauri.conf.json",

					"Element/Mountain/Configuration/Source",

					"Element/Sky/Source",

					"Element/Wind/Source",

					"Element/Rest/Configuration/Source",

					"Element/Common/Configuration/Source",

					"Element/Cocoon/Source",

					"Substrate/Hosted/Source/MIME/FromExtension.rs",

					".config/land/profiles.toml",

					".config/land/generated/pairings.toml",

					".config/land/generated/Profile_Descriptors.rs",

					".config/land/generated/profiles",

					"Element/Mountain/Cargo.toml",

					"Element/Maintain/Configuration/Source/Codegen/Output/Tier/CargoFeatures.rs",

					"Element/Maintain/Configuration/Source/Codegen/Output/Tier/Table/Capabilities.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Tauri/Security.rs",

					"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs",

					"Element/Mountain/Configuration/Generated/Tauri/Manifest.json",

					"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

					"Element/Mountain/Configuration/Generated/Tauri/Profiles",

					"Element/Mountain/permissions/default.toml",

					"Element/Mountain/permissions/profiles",

					"Element/Mountain/capabilities",
				],

				Regen:"cargo run -q -p Maintain -- Tools TauriSurface Generate",

				Policy:"CheckedIn",

				Gate:"tauri-surface",
			},

			Run:Run_TauriSurface,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Machine,

					&crate::Tools::Derive::TauriSurfaceInput {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Machine,

					&crate::Tools::Derive::TauriSurfaceInput {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::Tools::Derive::BuildConfigDomain::ID,

			Version:crate::Tools::Derive::BuildConfigDomain::VERSION,

			Description:"Build configuration validator rows",

			Ledger:Ledger_Row {
				ID:"tools.build-config",

				Domain:"Maintain",

				Producer:"Maintain Tools BuildConfig",

				Source:"Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					".cargo/config.toml",

					"Cargo.toml",

					"Element/Mountain/tauri.conf.json",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Configure_Tauri.rs",
				],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- Tools BuildConfig",

				Policy:"DirectiveOnly",

				Gate:"build-config",
			},

			Run:Run_BuildConfig,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::BuildConfigDomain>(
					Machine,

					&crate::Tools::Derive::BuildConfigInput {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::BuildConfigDomain>(
					Machine,

					&crate::Tools::Derive::BuildConfigInput {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::Tools::Derive::NLSDomain::ID,

			Version:crate::Tools::Derive::NLSDomain::VERSION,

			Description:"NLS artifact validation rows",

			Ledger:Ledger_Row {
				ID:"tools.nls",

				Domain:"Maintain",

				Producer:"Maintain Tools NLS",

				Source:"Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&["Element/Rest/Target/Bundle"],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- Tools NLS",

				Policy:"DirectiveOnly",

				Gate:"nls",
			},

			Run:Run_NLS,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::NLSDomain>(
					Machine,

					&crate::Tools::Derive::NLSInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::NLSDomain>(
					Machine,

					&crate::Tools::Derive::NLSInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},
		},

		Entry {
			ID:<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::ID,

			Version:<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::VERSION,

			Description:"Generated-artifact provenance manifest: versions, schemas, regeneration commands and content digests",

			Ledger:Ledger_Row {
				ID:"Maintain.Provenance",

				Domain:"Maintain",

				Producer:"Maintain Provenance",

				Source:"Element/Maintain/Configuration/Source/Provenance/Domain.rs",

				Version:"1",

				Schema:"Land.Provenance/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Model/Generation.json",

					"Element/Maintain/Configuration/Source/Provenance",
				],

				Outputs:&["Element/Maintain/Model/Provenance.json"],

				Regen:"cargo run -q -p Maintain -- Provenance",

				Policy:"CheckedIn",

				Gate:"provenance",
			},

			Run:Run_Provenance,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Provenance::Domain::Domain>(
					Machine,

					&crate::Provenance::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Provenance::Domain::Domain>(
					Machine,

					&crate::Provenance::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::Derivation::RestFacts::Domain::ID,

			Version:crate::Derivation::RestFacts::Domain::VERSION,

			Description:"Rest fact snapshot derivation with freshness and auto-regeneration prelude",

			Ledger:Ledger_Row {
				ID:"Maintain.RestFacts",

				Domain:"Maintain",

				Producer:"Maintain.RestFacts",

				Source:"Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&["Element/Rest/Generated/Fact/manifest.json"],

				Outputs:&[],

				Regen:"cargo build -p Rest --bin Rest; then run `Maintain Facts` (or `Rest.exe Fact` with working directory Element/Rest)",

				Policy:"DirectiveOnly",

				Gate:"facts",
			},

			Run:Run_RestFacts,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::RestFacts::Domain>(
					Machine,

					&crate::Derivation::RestFacts::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::RestFacts::Domain>(
					Machine,

					&crate::Derivation::RestFacts::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::ContributionGraph::Derive::Domain::ID,

			Version:crate::ContributionGraph::Derive::Domain::VERSION,

			Description:"VS Code contribution graph with profile/feature liveness and generated tables",

			Ledger:Ledger_Row {
				ID:"Maintain.ContributionGraph",

				Domain:"Maintain",

				Producer:"Maintain ContributionGraph",

				Source:"Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",

				Version:"contribution-graph/1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/contribution-graph/Certificate.json",

				Inputs:&[
					"Element/Rest/Generated/Fact/commands.json",

					"Element/Rest/Generated/Fact/contributions.json",

					"Element/Rest/Generated/Fact/extensionpoints.json",

					"Element/Rest/Generated/Fact/keybindings.json",

					"Element/Rest/Generated/Fact/menus.json",
				],

				Outputs:&[
					"Element/Maintain/Configuration/Generated/ContributionGraph.rs",

					"Element/Maintain/Configuration/Generated/ContributionGraph.ts",

					"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts",

					"Element/Rest/Configuration/Generated/ContributionLiveness.rs",

					".config/land/generated/contribution-graph/Report.json",

					".config/land/generated/contribution-graph/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- ContributionGraph Emit",

				Policy:"CheckedIn",

				Gate:"ContributionGraphCheck",
			},

			Run:Run_ContributionGraph,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::ContributionGraph::Derive::Domain>(
					Machine,

					&crate::ContributionGraph::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::ContributionGraph::Derive::Domain>(
					Machine,

					&crate::ContributionGraph::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::Derivation::Conformance::Domain_ID,

			Version:crate::Derivation::Conformance::Domain_Version,

			Description:"Canonical provenance certificate for the deterministic Reactor conformance manifest",

			Ledger:Ledger_Row {
				ID:"Maintain.Conformance",

				Domain:"Maintain",

				Producer:"Maintain Conformance",

				Source:"Element/Maintain/Configuration/Source/Derivation/Conformance.rs",

				Version:"conformance/1",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",

				Inputs:&[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.json",

					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",

					"Substrate/Reactor/Source/Conformance.rs",

					"Substrate/Reactor/Source/Conformance/*.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance",

				Policy:"CheckedIn",

				Gate:"ConformanceGate",
			},

			Run:Run_Conformance,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::Conformance::Domain>(
					Machine,

					&crate::Derivation::Conformance::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::Conformance::Domain>(
					Machine,

					&crate::Derivation::Conformance::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},

		Entry {
			ID:crate::LanguageAssociations::Derive::Domain::ID,

			Version:crate::LanguageAssociations::Derive::Domain::VERSION,

			Description:"Derived VS Code language-association tables, aliases and built-in language ids",

			Ledger:Ledger_Row {
				ID:"Maintain.LanguageAssociations",

				Domain:"Maintain",

				Producer:"Maintain LanguageAssociations",

				Source:"Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",

				Version:"language-associations/1",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",

				Inputs:&[
					"Element/Rest/Generated/Fact/contributions.json",

					"Element/Mountain/Configuration/LanguageAssociations.json",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",

					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- LanguageAssociations",

				Policy:"CheckedIn",

				Gate:"LanguageAssociationsGate",
			},

			Run:Run_LanguageAssociations,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Machine,

					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Machine,

					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::AssetTables::Derive::Domain::ID,

			Version:crate::AssetTables::Derive::Domain::VERSION,

			Description:"Derived static asset MIME rows with cache/request policy flags and localized built-in theme tables",

			Ledger:Ledger_Row {
				ID:"Maintain.AssetTables",

				Domain:"Maintain",

				Producer:"Maintain AssetTables",

				Source:"Element/Maintain/Configuration/Source/AssetTables/Derive.rs",

				Version:"asset-tables/2",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",

				Inputs:&[
					"Substrate/Hosted/Source/MIME/FromExtension.rs",

					"Element/Rest/Generated/Fact/contributions.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-abyss/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-kimbie-dark/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-modern-icons/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai-dimmed/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-quietlight/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-red/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-seti/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-dark/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-light/package.nls.json",

					"Dependency/Microsoft/Dependency/Editor/extensions/theme-tomorrow-night-blue/package.nls.json",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",

					"Element/Sky/Source/Generated/Asset/Themes.ts",

					"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- AssetTables",

				Policy:"CheckedIn",

				Gate:"AssetTablesGate",
			},

			Run:Run_AssetTables,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::AssetTables::Derive::Domain>(
					Machine,

					&crate::AssetTables::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::AssetTables::Derive::Domain>(
					Machine,

					&crate::AssetTables::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::Derivation::DTO::Domain_ID,

			Version:crate::Derivation::DTO::Domain_Version,

			Description:"Common DTO Sky declarations and Mountain aliases derived from Rust DTO sources",

			Ledger:Ledger_Row {
				ID:"Maintain.Codegen.DTO",

				Domain:"Maintain",

				Producer:"Maintain Codegen DTO",

				Source:"Element/Maintain/Configuration/Source/Codegen/Generator/DTO/Fn.rs",

				Version:"1.0.0",

				Schema:"Land.Codegen.DTO/1",

				Certificate:"Element/Sky/Source/Generated/DTO/Certificate.json",

				Inputs:&[
					"Element/Common/Configuration/DTO.json",

					"Element/Common/Configuration/Source",

					"Element/Mountain/Configuration/DTO.json",

					"Element/Mountain/Configuration/Source",
				],

				Outputs:&[
					"Element/Sky/Source/Generated/DTO",

					"Element/Mountain/Configuration/Generated/DTO",

					"Element/Sky/Source/Generated/DTO/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- Codegen DTO",

				Policy:"CheckedIn",

				Gate:"DTOParity",
			},

			Run:|Machine, Root| {
				let Outcome = Machine.Derive::<crate::Derivation::DTO::Domain>(
					&crate::Derivation::DTO::Input::New(Root),
				)?;

				Ok(Outcome.Certificate)
			},

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::DTO::Domain>(
					Machine,

					&crate::Derivation::DTO::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::DTO::Domain>(
					Machine,

					&crate::Derivation::DTO::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::Derivation::ReactorDescriptors::Domain_ID,

			Version:crate::Derivation::ReactorDescriptors::Domain_Version,

			Description:"Derive and validate ReactorCommands/ReactorDomainCommands descriptor metadata from Common channel, Store vocabulary and authored row policy",

			Ledger:Ledger_Row {
				ID:"Maintain.ReactorDescriptors",

				Domain:"Maintain",

				Producer:"Maintain ReactorDescriptors",

				Source:"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",

					"Substrate/Store/Source/Foundation/Vocabulary.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Descriptor/Rows.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Descriptor/Rows.rs",
				],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- Gate",

				Policy:"DirectiveOnly",

				Gate:"ReactorDescriptorsCheck",
			},

			Run:|Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Derivation::ReactorDescriptors::Domain>(
						&crate::Derivation::ReactorDescriptors::Input::New(
							Root.to_path_buf(),
						),
					)?;

				Ok(Outcome.Certificate)
			},

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::ReactorDescriptors::Domain>(
					Machine,

					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::ReactorDescriptors::Domain>(
					Machine,

					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},

		Entry {
			ID:<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::ID,

			Version:<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::VERSION,

			Description:"Typed Rust command-wire enums, row tables and wire() dispatch derived from Reactor descriptor rows and typed command enum declarations",

			Ledger:Ledger_Row {
				ID:"Maintain.CommandWire",

				Domain:"Maintain",

				Producer:"Maintain CommandWire",

				Source:"Element/Maintain/Configuration/Source/CommandWire/Derive.rs",

				Version:"command-wire/1",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",

				Inputs:&[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Command.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Descriptor/Rows.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Command.rs",

					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Descriptor/Rows.rs",

					"Substrate/Store/Source/Foundation/Vocabulary.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",

					"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- CommandWire",

				Policy:"CheckedIn",

				Gate:"CommandWireCheck",
			},

			Run:Run_CommandWire,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::CommandWire::Derive::Domain>(
					Machine,

					&crate::CommandWire::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::CommandWire::Derive::Domain>(
					Machine,

					&crate::CommandWire::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::Derivation::TestBuild::Domain_ID,

			Version:crate::Derivation::TestBuild::Domain_Version,

			Description:"Static upstream test-build contract (harness assets, test pins, applicability overlay, defaults) and its build-only provenance certificate",

			Ledger:Ledger_Row {
				ID:"Maintain.TestBuildContract",

				Domain:"Maintain",

				Producer:"Maintain TestBuildContract",

				Source:"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",

				Version:"test-build-contract/1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Configuration/Source/Test/Stage/Harness.rs",

					"Element/Rest/Configuration/Source/Test/Gate/Roots.rs",

					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",

					"package.json",

					"Element/Rest/Test/Upstream/Applicability/land.json",

					"Element/Sky/Source/Workbench/TestHarness",

					"Element/Rest/Test/Upstream/Run.mjs",

					"Element/Rest/Test/Upstream/Build.ps1",

					"Element/Rest/Test/Upstream/ElectronOracle.mjs",

					"Element/Mountain/Test/Run.ps1",

					"Element/Mountain/Test/App/TauriIPCTransport.test.mjs",

					"Element/Rest/Configuration/Test/Program.json",

					"Element/Rest/Configuration/Source/Test/Build/Program.rs",

					"Element/Mountain/Configuration/Test/Program.json",

					"Element/Cocoon/Configuration/Test/Program.json",
				],

				Outputs:&["Target/land-test/TestBuildContract.certificate.json"],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract",

				Policy:"BuildOnly",

				Gate:"TestBuildContractCheck",
			},

			Run:Run_TestBuildContract,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::TestBuild::Domain>(
					Machine,

					&crate::Derivation::TestBuild::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			// Build-only artifact: the certificate is emitted per test build
			// under Target/land-test and never checked in, so the generic
			// repository freshness check has nothing committed to compare
			// against. `Machine::Check` still works for a concrete input.
			Check:|_Machine, _Root| Ok(Vec::new()),
		},

		Entry {
			ID:crate::DecisionPolicy::Derive::Domain::ID,

			Version:crate::DecisionPolicy::Derive::Domain::VERSION,

			Description:"Generated decision policy: feature, capability, profile-capability and operation-class decisions with provenance",

			Ledger:Ledger_Row {
				ID:"Maintain.DecisionPolicy",

				Domain:"Maintain",

				Producer:"Maintain DecisionPolicy",

				Source:"Element/Maintain/Configuration/Source/DecisionPolicy/Derive.rs",

				Version:"decision-policy/2",

				Schema:"Land.DecisionPolicy/1",

				Certificate:"",

				Inputs:&[
					".config/land/generated/feature-core/FeatureCore.json",

					"Element/Maintain/Configuration/Source/DecisionPolicy",
				],

				Outputs:&[
					"Element/Sky/Source/Generated/DecisionPolicy/DecisionPolicy.ts",

					"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs",
				],

				Regen:"cargo run -q -p Maintain -- DecisionPolicy",

				Policy:"CheckedIn",

				Gate:"DecisionPolicyCheck",
			},

			Run:Run_DecisionPolicy,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::DecisionPolicy::Derive::Domain>(
					Machine,

					&crate::DecisionPolicy::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::DecisionPolicy::Derive::Domain>(
					Machine,

					&crate::DecisionPolicy::Derive::Input::New(Root),
				)
			},
		},

		Entry {
			ID:crate::StateAuthority::Domain::ID,

			Version:crate::StateAuthority::Domain::VERSION,

			Description:"Generated single-authority state matrix: per-domain owner, upstream service fact, Sky projection/gate and mirror verdict",

			Ledger:Ledger_Row {
				ID:"Maintain.StateAuthority",

				Domain:"Maintain",

				Producer:"Maintain StateAuthority",

				Source:"Element/Maintain/Configuration/Source/StateAuthority.rs",

				Version:"state-authority/1",

				Schema:"Land.StateAuthority/1",

				Certificate:"",

				Inputs:&[
					"Element/Sky/Model/Services.json",

					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

					"Element/Sky/Source/Function/Sky/Bridge",

					"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",

					"Element/Wind/Source/IPC/SkyEvent.ts",
				],

				Outputs:&[
					"Element/Sky/Source/Generated/StateAuthority/StateAuthority.ts",
				],

				Regen:"cargo run -q -p Maintain -- StateAuthority",

				Policy:"CheckedIn",

				Gate:"StateAuthorityCheck",
			},

			Run:Run_StateAuthority,

			// Emit writes the typed TypeScript projection and publishes the
			// same derived rows into `Target/Knowledge.redb`, so the build's
			// catalog emit loop populates the derived-knowledge store too.
			// `Publish_To` takes the memoized typed output instead of deriving
			// a second time.
			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<crate::StateAuthority::Domain>(
					Machine,

					&crate::StateAuthority::Input::New(Root),
				)?;

				let Outcome = Machine
					.Derive::<crate::StateAuthority::Domain>(
						&crate::StateAuthority::Input::New(Root),
					)?;

				crate::StateAuthority::Publish_To(
					&Root.join("Target").join("Knowledge.redb"),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.StateAuthority", Why))?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::StateAuthority::Domain>(
					Machine,

					&crate::StateAuthority::Input::New(Root),
				)
			},
		},
	]
}

/// Structural validation of the registry: no empty ids/versions/descriptions,
/// no duplicate ids and no non-canonical id spelling; every `Ledger_Row` has
/// non-empty columns, a unique ledger id, an allowed policy that matches its
/// declared outputs, non-empty inputs and a certificate that is one of its
/// outputs. Path existence and exact ledger correspondence are checked by
/// `Ledger_Findings(Root)`.
pub fn Validate() -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Seen:std::collections::BTreeSet<&'static str> =
		std::collections::BTreeSet::new();

	let mut Seen_Ledger:std::collections::BTreeSet<&'static str> =
		std::collections::BTreeSet::new();

	for Each in All() {
		if Each.ID.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyID",
				"a registered derivation has an empty id",
				None,
			));
		}

		if Each.Version.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyVersion",
				format!("derivation `{}` has an empty version", Each.ID),
				Some(Each.ID),
			));
		}

		if Each.Description.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyDescription",
				format!("derivation `{}` has an empty description", Each.ID),
				Some(Each.ID),
			));
		}

		if !Seen.insert(Each.ID) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"DuplicateID",
				format!(
					"derivation `{}` is registered more than once",
					Each.ID
				),
				Some(Each.ID),
			));
		}

		if !Each.ID.chars().all(|Each| {
			Each.is_ascii_alphanumeric()
				|| matches!(Each, '.' | '_' | '-' | ':')
		}) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"InvalidID",
				format!(
					"derivation `{}` id must be ASCII letters, digits or . _ - :",
					Each.ID
				),
				Some(Each.ID),
			));
		}

		let Row = Each.Ledger;

		for (Field, Value) in [
			("ID", Row.ID),
			("Domain", Row.Domain),
			("Producer", Row.Producer),
			("Source", Row.Source),
			("Version", Row.Version),
			("Schema", Row.Schema),
			("Regen", Row.Regen),
			("Policy", Row.Policy),
			("Gate", Row.Gate),
		] {
			if Value.is_empty() {
				Findings.push(Finding::New(
					"Derivation.Catalog",
					Severity::Error,
					"EmptyLedgerField",
					format!(
						"derivation `{}` ledger field {Field} is empty",
						Each.ID
					),
					Some(Each.ID),
				));
			}
		}

		if !Seen_Ledger.insert(Row.ID) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"DuplicateLedgerID",
				format!(
					"derivation `{}` ledger id `{}` is projected more than once",
					Each.ID, Row.ID
				),
				Some(Each.ID),
			));
		}

		if Row.Inputs.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyLedgerInputs",
				format!(
					"derivation `{}` ledger row declares no inputs",
					Each.ID
				),
				Some(Each.ID),
			));
		}

		if !crate::Provenance::Contract::Policy_Allowed(Row.Policy) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"UnknownLedgerPolicy",
				format!(
					"derivation `{}` ledger policy `{}` is not CheckedIn, \
					 BuildOnly, Mixed or DirectiveOnly",
					Each.ID, Row.Policy
				),
				Some(Each.ID),
			));
		} else {
			let Outputs:Vec<String> =
				Row.Outputs.iter().map(|Each| (*Each).to_string()).collect();

			let Expected =
				crate::Provenance::Contract::Expected_Policy(&Outputs);

			if Row.Policy != Expected {
				Findings.push(Finding::New(
					"Derivation.Catalog",
					Severity::Error,
					"LedgerPolicyMismatch",
					format!(
						"derivation `{}` ledger policy `{}` does not match its \
						 outputs (expected `{Expected}`)",
						Each.ID, Row.Policy
					),
					Some(Each.ID),
				));
			}
		}

		if !Row.Certificate.is_empty()
			&& !Row.Outputs.iter().any(|Each| *Each == Row.Certificate)
		{
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"LedgerCertificateNotOutput",
				format!(
					"derivation `{}` certificate `{}` is not one of its declared \
					 outputs",
					Each.ID, Row.Certificate
				),
				Some(Each.ID),
			));
		}
	}

	Findings
}

/// Derive every registered domain with one shared machine at `Root`.
pub fn Run_All(
	Machine:&Machine,

	Root:&Path,
) -> Vec<(&'static str, Result<Certificate, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.ID, (Entry.Run)(Machine, Root)))
		.collect()
}

/// Look up one registered row by its stable domain id.
pub fn Find(ID:&str) -> Option<Entry> {
	All().into_iter().find(|Each| Each.ID == ID)
}

/// Derive every registered domain and write each domain's artifacts
/// write-if-changed through `Machine::Emit`.
pub fn Emit_All(
	Machine:&Machine,

	Root:&Path,
) -> Vec<(&'static str, Result<Vec<Emitted>, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.ID, (Entry.Emit)(Machine, Root)))
		.collect()
}

/// Derive every registered domain and report stale or missing artifact paths
/// without writing anything.
pub fn Check_All(
	Machine:&Machine,

	Root:&Path,
) -> Vec<(&'static str, Result<Vec<String>, Error>)> {
	// A Check is read-only: the shared machine's `Facts::Prelude` must verify
	// facts and refuse stale ones, never auto-regenerate them.
	let _Read_Only = crate::Facts::Read_Only::Enter();

	All()
		.into_iter()
		.map(|Entry| (Entry.ID, (Entry.Check)(Machine, Root)))
		.collect()
}

/// Emit one registered domain by id; `None` when the id is not registered.
pub fn Emit_One(
	ID:&str,

	Machine:&Machine,

	Root:&Path,
) -> Option<Result<Vec<Emitted>, Error>> {
	Find(ID).map(|Entry| (Entry.Emit)(Machine, Root))
}

/// Check one registered domain by id; `None` when the id is not registered.
pub fn Check_One(
	ID:&str,

	Machine:&Machine,

	Root:&Path,
) -> Option<Result<Vec<String>, Error>> {
	// A Check is read-only: see `Check_All`.
	let _Read_Only = crate::Facts::Read_Only::Enter();

	Find(ID).map(|Entry| (Entry.Check)(Machine, Root))
}

/// Convenience root type for callers that hold a repository path.
pub fn Root(Path:&Path) -> PathBuf { Path.to_path_buf() }
