//! # Derivation::Catalog: the one registry of shared compile-time domains
//!
//! ## Contract
//!
//! - `Entry { ID, Version, Description, Ledger, Run, Emit, Check }`: one
//!   registered domain. Identity, version, description and the
//!   generation-ledger projection come from `crate::Registry::Derivations()`;
//!   this module owns only the typed behaviour adapters (`Behaviors`:
//!   Run/Emit/Check closures and the implemented domain id/version accessors).
//! - `All()`: every `Registry::Derivations()` row paired with its behaviour, in
//!   registry order. A registry row without behaviour still appears (with
//!   failing fallbacks) so `Registry::Validate()` reports `MissingBehavior`
//!   instead of silently dropping the domain.
//! - `Ledger_Findings(Root)` delegates to `Registry::Ledger_Findings(Root)`,
//!   the strict check that the published `DerivedGenerationRegistry` rows in
//!   `Target/Knowledge.redb` equal the typed `Registry` tables.
//! - `Validate()` delegates to `Registry::Validate()`: structural and
//!   cross-table checks including behavior domain id/version drift.
//! - `Shared_Machine()`, `Run_All`, `Emit_All`, `Check_All`, `Emit_One`,
//!   `Check_One`, `Find`, `JSON`, `Ledger_JSON` keep their previous semantics.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (for example NLS locale
//!   overrides) are registered with their default options; callers that need
//!   other inputs call `Machine::Derive::<Domain>` directly.
//! - The ledger rows are projected from the typed `Registry` tables; update
//!   `Registry.rs`/`Registry/` (never a generated copy) and publish the
//!   `DerivedGenerationRegistry` rows with `Maintain Build` or `Maintain
//!   Provenance`.

/// Schema tag of the catalog registry projection.
pub const Schema:&str = "Land.DerivationCatalog/1";

/// One registered derivation domain.
#[derive(Clone, Copy)]
pub struct Entry {
	pub ID:&'static str,

	pub Version:&'static str,

	pub Description:&'static str,

	/// Generation-ledger projection of this domain (from
	/// `Registry::Derivations()`).
	pub Ledger:Ledger_Row,

	pub Run:fn(&Machine, &Path) -> Result<Certificate, Error>,

	/// Derive and write the domain's artifacts write-if-changed.
	pub Emit:fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	/// Derive and report every stale or missing artifact path; writes nothing.
	pub Check:fn(&Machine, &Path) -> Result<Vec<String>, Error>,
}

/// Typed behaviour for one catalog domain.
#[derive(Clone, Copy)]
struct Behavior {
	ID:&'static str,

	Domain_ID:fn() -> &'static str,

	Version:fn() -> &'static str,

	Run:fn(&Machine, &Path) -> Result<Certificate, Error>,

	Emit:fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	Check:fn(&Machine, &Path) -> Result<Vec<String>, Error>,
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
				Machine::With_Prelude_And_Store(Prelude, {
					let Eliminated:std::sync::Arc<
						dyn Hosted::Derivation::Store,
					> = std::sync::Arc::new(
						Hosted::Derivation::FileStore::New(Root.join("store")),
					);

					Eliminated
				})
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
		"CertificatePolicy":Row.Certificate_Policy,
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
/// domain in catalog order. The typed `Registry` tables mirror these rows and
/// the published `DerivedGenerationRegistry` rows are projected from them;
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

/// Every domain behaviour adapter; the registry owns the metadata.
fn Behaviors() -> Vec<Behavior> {
	vec![
		Behavior {
			ID:"Maintain.FactKeys",

			Domain_ID:|| ::Derive::FactKeys::Domain::Domain::ID,

			Version:|| ::Derive::FactKeys::Domain::Domain::VERSION,

			Run:Run_FactKeys,

			Emit:|Machine, Root| {
				Emit_Domain::<::Derive::FactKeys::Domain::Domain>(
					Root, Machine,
					&::Derive::FactKeys::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<::Derive::FactKeys::Domain::Domain>(
					Root, Machine,
					&::Derive::FactKeys::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.KnowledgeDCE",

			Domain_ID:|| crate::Derivation::KnowledgeDCE::Domain::ID,

			Version:|| crate::Derivation::KnowledgeDCE::Domain::VERSION,

			Run:Run_KnowledgeDCE,

			Emit:|Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
						Root, Machine,
						&crate::Derivation::KnowledgeDCE::Input::New(
							Root.to_path_buf(),
						),
					)?;

				crate::KnowledgeDCE::Rows::Publish(Root).map_err(|Why| {
					Hosted::Derivation::Error::Fn("Maintain.KnowledgeDCE", Why)
				})?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
					Root, Machine,
					&crate::Derivation::KnowledgeDCE::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},
		Behavior {
			ID:"Maintain.ServiceGraph",

			Domain_ID:|| crate::Derivation::ServiceGraph::Domain::ID,

			Version:|| crate::Derivation::ServiceGraph::Domain::VERSION,

			Run:Run_ServiceGraph,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Root, Machine,
					&crate::Derivation::ServiceGraph::Input {
						Root:Root.to_path_buf(),

						Options:crate::ServiceGraph::Options::Struct::default(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Root, Machine,
					&crate::Derivation::ServiceGraph::Input {
						Root:Root.to_path_buf(),

						Options:crate::ServiceGraph::Options::Struct::default(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain::FeatureMatrix",

			Domain_ID:|| crate::FeatureMatrix::Derive::Domain::ID,

			Version:|| crate::FeatureMatrix::Derive::Domain::VERSION,

			Run:Run_FeatureMatrix,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Root, Machine,
					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Root, Machine,
					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.FeatureCore",

			Domain_ID:|| crate::FeatureCore::Derive::Domain::ID,

			Version:|| crate::FeatureCore::Derive::Domain::VERSION,

			Run:Run_FeatureCore,

			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<crate::FeatureCore::Derive::Domain>(
					Root, Machine,
					&crate::FeatureCore::Derive::Input::New(Root),
				)?;

				crate::FeatureCore::Graph::Publish(Root)
					.map_err(|Why| Error::Fn("Maintain.FeatureCore", Why))?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureCore::Derive::Domain>(
					Root, Machine,
					&crate::FeatureCore::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.FeatureConformance",

			Domain_ID:|| crate::FeatureConformance::Derive::Domain::ID,

			Version:|| crate::FeatureConformance::Derive::Domain::VERSION,

			Run:Run_FeatureConformance,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::FeatureConformance::Derive::Domain>(
					Root, Machine,
					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::FeatureConformance::Derive::Domain>(
					Root, Machine,
					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Store.Freeze.Platform",

			Domain_ID:|| Store::Build::Freeze::Platform::Derivation::ID,

			Version:|| Store::Build::Freeze::Platform::Derivation::VERSION,

			Run:Run_PlatformFreeze,

			Emit:|Machine, Root| {
				Emit_Domain::<
					Store::Build::Freeze::Platform::Derivation::PlatformFreeze,
				>(
					Root, Machine,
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
		Behavior {
			ID:"tools.tauri-surface",

			Domain_ID:|| crate::Tools::Derive::TauriSurfaceDomain::ID,

			Version:|| crate::Tools::Derive::TauriSurfaceDomain::VERSION,

			Run:Run_TauriSurface,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Root, Machine,
					&crate::Tools::Derive::TauriSurfaceInput {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Root, Machine,
					&crate::Tools::Derive::TauriSurfaceInput {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"tools.build-config",

			Domain_ID:|| crate::Tools::Derive::BuildConfigDomain::ID,

			Version:|| crate::Tools::Derive::BuildConfigDomain::VERSION,

			Run:Run_BuildConfig,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::BuildConfigDomain>(
					Root, Machine,
					&crate::Tools::Derive::BuildConfigInput {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::BuildConfigDomain>(
					Root, Machine,
					&crate::Tools::Derive::BuildConfigInput {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"tools.nls",

			Domain_ID:|| crate::Tools::Derive::NLSDomain::ID,

			Version:|| crate::Tools::Derive::NLSDomain::VERSION,

			Run:Run_NLS,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::NLSDomain>(
					Root, Machine,
					&crate::Tools::Derive::NLSInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::NLSDomain>(
					Root, Machine,
					&crate::Tools::Derive::NLSInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.Provenance",

			Domain_ID:|| {
				<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::ID
			},

			Version:|| {
				<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::VERSION
			},

			Run:Run_Provenance,

			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<crate::Provenance::Domain::Domain>(
					Root, Machine,
					&crate::Provenance::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)?;

				crate::Provenance::Manifest::Publish(Root).map_err(|Why| {
					Hosted::Derivation::Error::Fn("Maintain.Provenance", Why)
				})?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Provenance::Domain::Domain>(
					Root, Machine,
					&crate::Provenance::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.RestFacts",

			Domain_ID:|| crate::Derivation::RestFacts::Domain::ID,

			Version:|| crate::Derivation::RestFacts::Domain::VERSION,

			Run:Run_RestFacts,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::RestFacts::Domain>(
					Root, Machine,
					&crate::Derivation::RestFacts::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::RestFacts::Domain>(
					Root, Machine,
					&crate::Derivation::RestFacts::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.ContributionGraph",

			Domain_ID:|| crate::ContributionGraph::Derive::Domain::ID,

			Version:|| crate::ContributionGraph::Derive::Domain::VERSION,

			Run:Run_ContributionGraph,

			Emit:|Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::ContributionGraph::Derive::Domain>(
						Root, Machine,
						&crate::ContributionGraph::Derive::Input::New(Root),
					)?;

				crate::ContributionGraph::Render::Publish(Root).map_err(
					|Why| {
						Hosted::Derivation::Error::Fn(
							"Maintain.ContributionGraph",
							Why,
						)
					},
				)?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::ContributionGraph::Derive::Domain>(
					Root, Machine,
					&crate::ContributionGraph::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.Conformance",

			Domain_ID:|| crate::Derivation::Conformance::Domain_ID,

			Version:|| crate::Derivation::Conformance::Domain_Version,

			Run:Run_Conformance,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::Conformance::Domain>(
					Root, Machine,
					&crate::Derivation::Conformance::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::Conformance::Domain>(
					Root, Machine,
					&crate::Derivation::Conformance::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.LanguageAssociations",

			Domain_ID:|| crate::LanguageAssociations::Derive::Domain::ID,

			Version:|| crate::LanguageAssociations::Derive::Domain::VERSION,

			Run:Run_LanguageAssociations,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Root, Machine,
					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Root, Machine,
					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.AssetTables",

			Domain_ID:|| crate::AssetTables::Derive::Domain::ID,

			Version:|| crate::AssetTables::Derive::Domain::VERSION,

			Run:Run_AssetTables,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::AssetTables::Derive::Domain>(
					Root, Machine,
					&crate::AssetTables::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::AssetTables::Derive::Domain>(
					Root, Machine,
					&crate::AssetTables::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.Codegen.DTO",

			Domain_ID:|| ::Codegen::Derivation::DTO::Domain_ID,

			Version:|| ::Codegen::Derivation::DTO::Domain_Version,

			Run:|Machine, Root| {
				let Outcome = Machine
					.Derive::<::Codegen::Derivation::DTO::Domain>(
						&::Codegen::Derivation::DTO::Input::New(Root),
					)?;

				Ok(Outcome.Certificate)
			},

			// The folded cross-language contract codecs are part of the DTO
			// domain; a Catalog emit also publishes the typed CrossLanguage
			// rows into `Target/Knowledge.redb` (the `Codegen DTO` generator
			// does the same after a real `Machine::Emit`).
			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<::Codegen::Derivation::DTO::Domain>(
					Root, Machine,
					&::Codegen::Derivation::DTO::Input::New(Root),
				)?;

				::Codegen::Contract::Derived::Publish(Root)
					.map_err(|Why| Error::Fn("Maintain.Codegen.DTO", Why))?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<::Codegen::Derivation::DTO::Domain>(
					Root, Machine,
					&::Codegen::Derivation::DTO::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.ReactorDescriptors",

			Domain_ID:|| crate::Derivation::ReactorDescriptors::Domain_ID,

			Version:|| crate::Derivation::ReactorDescriptors::Domain_Version,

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
					Root, Machine,
					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::ReactorDescriptors::Domain>(
					Root, Machine,
					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},
		Behavior {
			ID:"Maintain.CommandWire",

			Domain_ID:|| {
				<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::ID
			},

			Version:|| {
				<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::VERSION
			},

			Run:Run_CommandWire,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::CommandWire::Derive::Domain>(
					Root, Machine,
					&crate::CommandWire::Derive::Input::New(Root),
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::CommandWire::Derive::Domain>(
					Root, Machine,
					&crate::CommandWire::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.TestBuildContract",

			Domain_ID:|| crate::Derivation::TestBuild::Domain_ID,

			Version:|| crate::Derivation::TestBuild::Domain_Version,

			Run:Run_TestBuildContract,

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::TestBuild::Domain>(
					Root, Machine,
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
		Behavior {
			ID:"Maintain.DecisionPolicy",

			Domain_ID:|| crate::DecisionPolicy::Derive::Domain::ID,

			Version:|| crate::DecisionPolicy::Derive::Domain::VERSION,

			Run:Run_DecisionPolicy,

			// Emit writes the typed TypeScript/Rust projections and publishes
			// the same decisions as typed `Derived::DecisionPolicy` rows into
			// `Target/Knowledge.redb`, so the build's catalog emit loop
			// populates the derived-knowledge store too. `Publish_To` takes
			// the memoized typed output instead of deriving a second time.
			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<crate::DecisionPolicy::Derive::Domain>(
					Root, Machine,
					&crate::DecisionPolicy::Derive::Input::New(Root),
				)?;

				let Outcome = Machine.Derive::<crate::DecisionPolicy::Derive::Domain>(
					&crate::DecisionPolicy::Derive::Input::New(Root),
				)?;

				crate::DecisionPolicy::Rows::Publish_To(
					&Root
						.join(Common::Profile::Layout::Build::StoreFile::Const),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.DecisionPolicy", Why))?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::DecisionPolicy::Derive::Domain>(
					Root, Machine,
					&crate::DecisionPolicy::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.StateAuthority",

			Domain_ID:|| crate::StateAuthority::Domain::ID,

			Version:|| crate::StateAuthority::Domain::VERSION,

			Run:Run_StateAuthority,

			// Emit writes the typed TypeScript projection and publishes the
			// same derived rows into `Target/Knowledge.redb`, so the build's
			// catalog emit loop populates the derived-knowledge store too.
			// `Publish_To` takes the memoized typed output instead of deriving
			// a second time.
			Emit:|Machine, Root| {
				let Emitted = Emit_Domain::<crate::StateAuthority::Domain>(
					Root, Machine,
					&crate::StateAuthority::Input::New(Root),
				)?;

				let Outcome = Machine.Derive::<crate::StateAuthority::Domain>(
					&crate::StateAuthority::Input::New(Root),
				)?;

				crate::StateAuthority::Publish_To(
					&Root
						.join(Common::Profile::Layout::Build::StoreFile::Const),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.StateAuthority", Why))?;

				Ok(Emitted)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::StateAuthority::Domain>(
					Root, Machine,
					&crate::StateAuthority::Input::New(Root),
				)
			},
		},
		Behavior {
			ID:"Maintain.Ownership",

			Domain_ID:|| crate::Ownership::Contract::Domain_ID,

			Version:|| crate::Ownership::Contract::Domain_Version,

			Run:|Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Ownership::Domain::Domain>(
						&crate::Ownership::Domain::Input {
							Root:Root.to_path_buf(),
						},
					)?;

				Ok(Outcome.Certificate)
			},

			Emit:|Machine, Root| {
				Emit_Domain::<crate::Ownership::Domain::Domain>(
					Root, Machine,
					&crate::Ownership::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<crate::Ownership::Domain::Domain>(
					Root, Machine,
					&crate::Ownership::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID:"Maintain.WorkspaceTopology",

			Domain_ID:|| {
				crate::Build::Resolution::WorkspaceTopology::Contract::Domain_ID
			},

			Version:|| {
				crate::Build::Resolution::WorkspaceTopology::Contract::Domain_Version
			},

			Run:|Machine, Root| {
				let Outcome = Machine
					.Derive::<
						crate::Build::Resolution::WorkspaceTopology::Domain::Domain,

					>(
						&crate::Build::Resolution::WorkspaceTopology::Domain::Input {
							Root:Root.to_path_buf(),
						},
					)?;

				Ok(Outcome.Certificate)
			},

			Emit:|Machine, Root| {
				Emit_Domain::<
					crate::Build::Resolution::WorkspaceTopology::Domain::Domain,

				>(
					Root, Machine,

					&crate::Build::Resolution::WorkspaceTopology::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},

			Check:|Machine, Root| {
				Check_Domain::<
					crate::Build::Resolution::WorkspaceTopology::Domain::Domain,

				>(
					Root, Machine,

					&crate::Build::Resolution::WorkspaceTopology::Domain::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
	]
}

fn Run_FactKeys(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<::Derive::FactKeys::Domain::Domain>(
		&::Derive::FactKeys::Domain::Input { Root:Root.to_path_buf() },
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
	Root:&Path,

	Machine:&Machine,

	Input:&D::Input,
) -> Result<Vec<Emitted>, Error> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Derived = match Machine.Derive::<D>(Input) {
				Ok(Derived) => Derived,

				Err(Why) => {
					return (
						Err(Why),
						Hosted::Stage::Cache_Status::Miss,
						Hosted::Stage::Why_Rebuilt::Unknown,
						None,
						None,
					);
				},
			};

			let Input_Digest = Derived.Key.0.clone();

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-derivation",
				D::ID,
				&format!("{}@{}", D::ID, D::VERSION),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&crate::Provenance::Digest::Configuration_Digest(&[
					("stage", "maintain-derivation"),
					("machine", Machine.Version()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				Root,
				&Identity,
				|Outputs| Hosted::Stage::Cache::Files_Current_At(Root, Outputs),
			);

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					let Emitted = Marker
						.Outputs
						.iter()
						.map(|Each| Emitted {
							Path:match Path::new(&Each.At).is_absolute() {
								true => PathBuf::from(&Each.At),

								false => Root.join(&Each.At),
							},

							Changed:false,
						})
						.collect();

					(
						Ok(Emitted),
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Some(Input_Digest),
						Some(Marker.Output_Digest),
					)
				},

				Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
					let Outcome = Machine.Emit::<D>(Input);

					let mut Output_Digest = None;

					if let Ok(Emission) = &Outcome {
						// Record every emitted artifact path, with an empty
						// digest when the file cannot be digested: omitting a
						// path would let a partial emission become a hit.
						let Outputs:Vec<Hosted::Stage::Cache::Output> =
							Emission
								.Emitted
								.iter()
								.map(|Each| Hosted::Stage::Cache::Output {
									At:Each
										.Path
										.strip_prefix(Root)
										.map(|Relative| {
											Hosted::Path::Slash::Fn(
												&Relative.to_string_lossy(),
											)
										})
										.unwrap_or_else(|_| {
											Each
												.Path
												.to_string_lossy()
												.into_owned()
										}),

									Digest:Hosted::Digest::File::Fn(&Each.Path)
										.unwrap_or_default(),
								})
								.collect();

						let Digest =
							Hosted::Stage::Cache::Digest_Outputs(&Outputs);

						let Marker = Hosted::Stage::Cache::Marker::New(
							D::ID,
							&Identity,
							&Digest,
							Outputs,
						);

						let _ = Hosted::Stage::Cache::Record(
							&Manager, Root, &Identity, &Marker,
						);

						Output_Digest = Some(Digest);
					}

					(
						Outcome.map(|Emission| Emission.Emitted),
						Cache,
						Why,
						Some(Input_Digest),
						Output_Digest,
					)
				},
			}
		});

	let Detail = match &Outcome {
		Ok(Emitted) => {
			let Changed = Emitted.iter().any(|Each| Each.Changed);

			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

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
		D::ID,
		"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// Shared check body: compare the rendered artifacts with disk without
/// writing and name every stale or missing path.
fn Check_Domain<D:Hosted::Derivation::Domain>(
	Root:&Path,

	Machine:&Machine,

	Input:&D::Input,
) -> Result<Vec<String>, Error> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest, Changed), Measured) =
		Hosted::Stage::Measure(|| {
			let Derived = match Machine.Derive::<D>(Input) {
				Ok(Derived) => Derived,

				Err(Why) => {
					return (
						Err(Why),
						Hosted::Stage::Cache_Status::Miss,
						Hosted::Stage::Why_Rebuilt::Unknown,
						None,
						None,
						false,
					);
				},
			};

			let Input_Digest = Derived.Key.0.clone();

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-derivation",
				D::ID,
				&format!("{}@{}", D::ID, D::VERSION),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&crate::Provenance::Digest::Configuration_Digest(&[
					("stage", "maintain-derivation"),
					("machine", Machine.Version()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Probe = Hosted::Stage::Cache::Probe(
				&Manager,
				&Identity,
				|Outputs| Hosted::Stage::Cache::Files_Current_At(Root, Outputs),
			);

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					(
						Ok(Vec::new()),
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Some(Input_Digest),
						Some(Marker.Output_Digest),
						false,
					)
				},

				Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
					let Artifacts = D::Artifacts(Input, &Derived.Value);

					let Emitted =
						Hosted::Derivation::Drift::Check_Artifacts(&Artifacts);

					let Changed = Emitted.iter().any(|Each| Each.Changed);

					let Output = match Derived.Certificate.Outputs.is_empty() {
						true => {
							Hosted::Stage::Digest_Text(Derived.Key.As_Str())
						},

						false => {
							Hosted::Stage::Digest_Rows(
								&Derived.Certificate.Outputs,
							)
						},
					};

					(
						Ok(Emitted
							.into_iter()
							.filter(|Each| Each.Changed)
							.map(|Each| {
								format!(
									"{}: stale or missing",
									Each.Path.display()
								)
							})
							.collect()),
						Cache,
						Why,
						Some(Input_Digest),
						Some(Output),
						Changed,
					)
				},
			}
		});

	let Detail = match &Outcome {
		Ok(_) => {
			let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
				.With_Changed(Changed);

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
		&format!("{}.Check", D::ID),
		"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// Fallback used when a registry derivation has no behaviour adapter yet.
fn Missing_Run(_Machine:&Machine, _Root:&Path) -> Result<Certificate, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Run behavior registered for this derivation"),
	))
}

fn Missing_Emit(_Machine:&Machine, _Root:&Path) -> Result<Vec<Emitted>, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Emit behavior registered for this derivation"),
	))
}

fn Missing_Check(_Machine:&Machine, _Root:&Path) -> Result<Vec<String>, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Check behavior registered for this derivation"),
	))
}

fn Missing_Domain_ID() -> &'static str { "" }

fn Missing_Version() -> &'static str { "" }

/// Every registered domain, built from `Registry::Derivations()` and paired
/// with its typed behaviour.
pub fn All() -> Vec<Entry> {
	let Behaviors = Behaviors();

	crate::Registry::Derivations()
		.iter()
		.map(|Row| {
			let Found = Behaviors
				.iter()
				.find(|Each| Each.ID == Row.ID)
				.copied()
				.unwrap_or(Behavior {
					ID:Row.ID,
					Domain_ID:Missing_Domain_ID,
					Version:Missing_Version,
					Run:Missing_Run,
					Emit:Missing_Emit,
					Check:Missing_Check,
				});

			Entry {
				ID:Row.ID,
				Version:Row.Version,
				Description:Row.Description,
				Ledger:Row.Ledger,
				Run:Found.Run,
				Emit:Found.Emit,
				Check:Found.Check,
			}
		})
		.collect()
}

/// The implemented domain ids and versions of every behavior adapter, for
/// `Registry::Validate()` drift checks.
pub fn Behavior_Domain_IDs() -> Vec<(&'static str, &'static str, &'static str)>
{
	Behaviors()
		.into_iter()
		.map(|Each| (Each.ID, (Each.Domain_ID)(), (Each.Version)()))
		.collect()
}

/// Compare the published `DerivedGenerationRegistry` rows with the typed
/// registry tables; delegates to the strict registry check. Read-only.
pub fn Ledger_Findings(Root:&Path) -> Vec<Finding> {
	crate::Registry::Ledger_Findings(Root)
}

/// Structural and cross-table validation of the registry; delegates to
/// `Registry::Validate()`.
pub fn Validate() -> Vec<Finding> { crate::Registry::Validate() }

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

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Certificate,
	Domain as _,
	Emitted,
	Error,
	Finding,
	Machine,
};

pub use crate::Registry::Ledger_Row;
