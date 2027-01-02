//! # Derivation::Catalog: the one registry of shared compile-time domains
//!
//! ## Contract
//!
//! - `Entry { ID, Version, Description, Ledger, Run, Emit, Check }`: one
//!   registered domain. Identity, version, description and the
//!   generation-ledger projection come from
//!   `::GeneratorRegistry::Derivation::Derivations::Fn()`; this module owns only the typed
//!   behaviour adapters (`Behaviors`: Run/Emit/Check closures and the
//!   implemented domain id/version accessors).
//! - `All()`: every `Registry::Derivations()` row paired with its behaviour, in
//!   registry order. A registry row without behaviour still appears (with
//!   failing fallbacks) so `Registry::Drift::Validate::Fn()` reports
//!   `MissingBehavior` instead of silently dropping the domain.
//! - `Ledger_Findings(Root)` delegates to
//!   `Registry::Drift::Findings::Fn(Root)`, the strict check that the published
//!   `DerivedGenerationRegistry` rows in `Target/Knowledge.redb` equal the
//!   typed `Registry` tables.
//! - `Validate()` delegates to `Registry::Drift::Validate::Fn()`: structural
//!   and cross-table checks including behavior domain id/version drift.
//! - `Shared_Machine()`, `Run_All`, `Emit_All`, `Check_All`, `Emit_One`,
//!   `Check_One` and `Find` keep their previous semantics; no parallel JSON
//!   registry or ledger projection lives here (the typed
//!   `Registry::Projection::Rows()` rows are the one published projection).
//! - `Emit_Domain` / `Check_Domain`: each derivation stage probes the shared
//!   stage cache with the derivation key. Artifact-bearing stages record their
//!   emitted files; zero-artifact stages record the verified
//!   `derivation:<Domain>#Output` digest row from `Hosted::Derivation`, so a
//!   marker only hits while the freshly derived output matches and an
//!   identity-only marker never hides a newly declared artifact. A
//!   zero-artifact domain with no verifiable output identity stays uncached and
//!   reports `Uncached` / `Always_Run`.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (for example NLS locale
//!   overrides) are registered with their default options; callers that need
//!   other inputs call `Machine::Derive::<Domain>` directly.
//! - The ledger rows are projected from the typed `Registry` tables (artifact
//!   derivations author their `Ledger_Row`; generator-section derivations
//!   project the single `Generators()` row); update `Registry.rs`/`Registry/`
//!   (never a generated copy) and publish the `DerivedGenerationRegistry` rows
//!   with `Maintain Build` or `Maintain Provenance`.

/// One registered derivation domain.
#[derive(Clone, Copy)]
pub struct Entry {
	pub ID: &'static str,

	pub Version: &'static str,

	pub Description: &'static str,

	/// Generation-ledger projection of this domain (from
	/// `Registry::Derivations()`).
	pub Ledger: Ledger_Row,

	pub Run: fn(&Machine, &Path) -> Result<Certificate, Error>,

	/// Derive and write the domain's artifacts write-if-changed.
	pub Emit: fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	/// Derive and report every stale or missing artifact path; writes nothing.
	pub Check: fn(&Machine, &Path) -> Result<Vec<String>, Error>,
}

/// Typed behaviour for one catalog domain.
#[derive(Clone, Copy)]
struct Behavior {
	ID: &'static str,

	Domain_ID: fn() -> &'static str,

	Version: fn() -> &'static str,

	Run: fn(&Machine, &Path) -> Result<Certificate, Error>,

	Emit: fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	Check: fn(&Machine, &Path) -> Result<Vec<String>, Error>,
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
	static SHARED: std::sync::OnceLock<Machine> = std::sync::OnceLock::new();

	SHARED.get_or_init(|| {
		use Hosted::Derivation::Incremental::{Mode, Policy};

		let Prelude: std::sync::Arc<dyn Hosted::Derivation::Prelude> =
			std::sync::Arc::new(::Facts::Prelude::Prelude);

		let Policy = Policy::From_Env();

		match (Policy.Mode, Policy.Root) {
			(Mode::Auto, Some(Root)) => {
				Machine::With_Prelude_And_Store(Prelude, {
					let Eliminated: std::sync::Arc<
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

/// Every domain behaviour adapter; the registry owns the metadata.
fn Behaviors() -> Vec<Behavior> {
	vec![
		Behavior {
			ID: "Maintain.FactKeys",

			Domain_ID: || ::DeriveFactKeys::FactKeys::Domain::Domain::ID,

			Version: || ::DeriveFactKeys::FactKeys::Domain::Domain::VERSION,

			Run: Run_FactKeys,

			Emit: |Machine, Root| {
				Emit_Domain::<::DeriveFactKeys::FactKeys::Domain::Domain>(
					Root,
					Machine,
					&::DeriveFactKeys::FactKeys::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<::DeriveFactKeys::FactKeys::Domain::Domain>(
					Root,
					Machine,
					&::DeriveFactKeys::FactKeys::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.KnowledgeDCE",

			Domain_ID: || crate::Derivation::KnowledgeDCE::Domain::ID,

			Version: || crate::Derivation::KnowledgeDCE::Domain::VERSION,

			Run: Run_KnowledgeDCE,

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
						Root,
						Machine,
						&crate::Derivation::KnowledgeDCE::Input::New(
							Root.to_path_buf(),
						),
					)?;

				crate::KnowledgeDCE::Rows::Publish(Root).map_err(|Why| {
					Hosted::Derivation::Error::Fn("Maintain.KnowledgeDCE", Why)
				})?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::KnowledgeDCE::Domain>(
					Root,
					Machine,
					&crate::Derivation::KnowledgeDCE::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},
		Behavior {
			ID: "Maintain.ServiceGraph",

			Domain_ID: || crate::Derivation::ServiceGraph::Domain::ID,

			Version: || crate::Derivation::ServiceGraph::Domain::VERSION,

			Run: Run_ServiceGraph,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Root,

					Machine,

					&::ServiceGraph::Derive::Input {
						Root:Root.to_path_buf(),

						Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::ServiceGraph::Domain>(
					Root,

					Machine,

					&::ServiceGraph::Derive::Input {
						Root:Root.to_path_buf(),

						Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain::FeatureMatrix",

			Domain_ID: || crate::FeatureMatrix::Derive::Domain::ID,

			Version: || crate::FeatureMatrix::Derive::Domain::VERSION,

			Run: Run_FeatureMatrix,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::FeatureMatrix::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureMatrix::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.FeatureCore",

			Domain_ID: || crate::FeatureCore::Derive::Domain::ID,

			Version: || crate::FeatureCore::Derive::Domain::VERSION,

			Run: Run_FeatureCore,

			Emit: |Machine, Root| {
				let Emitted = Emit_Domain::<crate::FeatureCore::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureCore::Derive::Input::New(Root),
				)?;

				crate::FeatureCore::Graph::Publish(Root)
					.map_err(|Why| Error::Fn("Maintain.FeatureCore", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::FeatureCore::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureCore::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.FeatureConformance",

			Domain_ID: || crate::FeatureConformance::Derive::Domain::ID,

			Version: || crate::FeatureConformance::Derive::Domain::VERSION,

			Run: Run_FeatureConformance,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::FeatureConformance::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::FeatureConformance::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureConformance::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.FeatureCoverage",

			Domain_ID: || crate::FeatureCoverage::Derive::Domain::ID,

			Version: || crate::FeatureCoverage::Derive::Domain::VERSION,

			Run: Run_FeatureCoverage,

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::FeatureCoverage::Derive::Domain>(
						Root,
						Machine,
						&crate::FeatureCoverage::Derive::Input::New(Root),
					)?;

				crate::FeatureCoverage::Render::Publish(Root).map_err(
					|Why| Error::Fn("Maintain.FeatureCoverage", Why),
				)?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::FeatureCoverage::Derive::Domain>(
					Root,
					Machine,
					&crate::FeatureCoverage::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Store.Freeze.Platform",

			Domain_ID: || Store::Build::Freeze::Platform::Derivation::ID,

			Version: || Store::Build::Freeze::Platform::Derivation::VERSION,

			Run: Run_PlatformFreeze,

			Emit: |Machine, Root| {
				Emit_Domain::<
					Store::Build::Freeze::Platform::Derivation::PlatformFreeze,
				>(
					Root,
					Machine,
					&Store::Build::Freeze::Platform::Derivation::Input {
						Root: Root.to_path_buf(),

						Variant: "default".to_string(),

						Env: BBTreeMap::new(),
					},
				)
			},

			// Build-only artifact: the certificate is emitted per build
			// target/variant, so the generic repository freshness check has
			// nothing committed to compare against. `Machine::Check` still
			// works when a caller holds a concrete input.
			Check: |_Machine, _Root| Ok(Vec::new()),
		},
		Behavior {
			ID: "tools.tauri-surface",

			Domain_ID: || crate::Tools::Derive::TauriSurfaceDomain::ID,

			Version: || crate::Tools::Derive::TauriSurfaceDomain::VERSION,

			Run: Run_TauriSurface,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::TauriSurfaceInput {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Tools::Derive::TauriSurfaceDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::TauriSurfaceInput {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "tools.build-config",

			Domain_ID: || crate::Tools::Derive::BuildConfigurationDomain::ID,

			Version: || crate::Tools::Derive::BuildConfigurationDomain::VERSION,

			Run: Run_BuildConfig,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::BuildConfigurationDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::BuildConfigurationInput {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Tools::Derive::BuildConfigurationDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::BuildConfigurationInput {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "tools.nls",

			Domain_ID: || crate::Tools::Derive::NLSDomain::ID,

			Version: || crate::Tools::Derive::NLSDomain::VERSION,

			Run: Run_NLS,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::NLSDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::NLSInput {
						Root: Root.to_path_buf(),

						Locale: None,

						Directories: Vec::new(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Tools::Derive::NLSDomain>(
					Root,
					Machine,
					&crate::Tools::Derive::NLSInput {
						Root: Root.to_path_buf(),

						Locale: None,

						Directories: Vec::new(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.Provenance",

			Domain_ID: || {
				<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::ID
			},

			Version: || {
				<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::VERSION
			},

			Run: Run_Provenance,

			Emit: |Machine, Root| {
				let Emitted = Emit_Domain::<crate::Provenance::Domain::Domain>(
					Root,
					Machine,
					&crate::Provenance::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)?;

				crate::Provenance::Manifest::Publish(Root).map_err(|Why| {
					Hosted::Derivation::Error::Fn("Maintain.Provenance", Why)
				})?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Provenance::Domain::Domain>(
					Root,
					Machine,
					&crate::Provenance::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.RestFacts",

			Domain_ID: || crate::Derivation::RestFacts::Domain::ID,

			Version: || crate::Derivation::RestFacts::Domain::VERSION,

			Run: Run_RestFacts,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::RestFacts::Domain>(
					Root,
					Machine,
					&crate::Derivation::RestFacts::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::RestFacts::Domain>(
					Root,
					Machine,
					&crate::Derivation::RestFacts::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.ContributionGraph",

			Domain_ID: || crate::ContributionGraph::Derive::Domain::ID,

			Version: || crate::ContributionGraph::Derive::Domain::VERSION,

			Run: Run_ContributionGraph,

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::ContributionGraph::Derive::Domain>(
						Root,
						Machine,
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

			Check: |Machine, Root| {
				Check_Domain::<crate::ContributionGraph::Derive::Domain>(
					Root,
					Machine,
					&crate::ContributionGraph::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.Conformance",

			Domain_ID: || crate::Derivation::Conformance::Domain_ID,

			Version: || crate::Derivation::Conformance::Domain_Version,

			Run: Run_Conformance,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::Conformance::Domain>(
					Root,
					Machine,
					&crate::Derivation::Conformance::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::Conformance::Domain>(
					Root,
					Machine,
					&crate::Derivation::Conformance::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.LanguageAssociations",

			Domain_ID: || crate::LanguageAssociations::Derive::Domain::ID,

			Version: || crate::LanguageAssociations::Derive::Domain::VERSION,

			Run: Run_LanguageAssociations,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Root,
					Machine,
					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::LanguageAssociations::Derive::Domain>(
					Root,
					Machine,
					&crate::LanguageAssociations::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.AssetTables",

			Domain_ID: || crate::AssetTables::Derive::Domain::ID,

			Version: || crate::AssetTables::Derive::Domain::VERSION,

			Run: Run_AssetTables,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::AssetTables::Derive::Domain>(
					Root,
					Machine,
					&crate::AssetTables::Derive::Input::New(Root),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::AssetTables::Derive::Domain>(
					Root,
					Machine,
					&crate::AssetTables::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.Codegen.DTO",

			Domain_ID: || ::CodegenDTOModel::Model::Domain_ID,

			Version: || ::CodegenDTOModel::Model::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<::CodegenDTO::Derivation::DTO::Domain>(
						&::CodegenDTO::Derivation::DTO::Input::New(Root),
					)?;

				Ok(Outcome.Certificate)
			},

			// The folded cross-language contract codecs are part of the DTO
			// domain; a Catalog emit also publishes the typed CrossLanguage
			// rows into `Target/Knowledge.redb` (the `Codegen DTO` generator
			// does the same after a real `Machine::Emit`).
			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<::CodegenDTO::Derivation::DTO::Domain>(
						Root,
						Machine,
						&::CodegenDTO::Derivation::DTO::Input::New(Root)
							.With_Record(true),
					)?;

				::CodegenContract::Contract::Derived::Publish(Root)
					.map_err(|Why| Error::Fn("Maintain.Codegen.DTO", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<::CodegenDTO::Derivation::DTO::Domain>(
					Root,
					Machine,
					&::CodegenDTO::Derivation::DTO::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.ReactorDescriptors",

			Domain_ID: || crate::Derivation::ReactorDescriptors::Domain_ID,

			Version: || crate::Derivation::ReactorDescriptors::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Derivation::ReactorDescriptors::Domain>(
					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)?;

				Ok(Outcome.Certificate)
			},

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::ReactorDescriptors::Domain>(
					Root,
					Machine,
					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::ReactorDescriptors::Domain>(
					Root,
					Machine,
					&crate::Derivation::ReactorDescriptors::Input::New(
						Root.to_path_buf(),
					),
				)
			},
		},
		Behavior {
			ID: "Maintain.CommandWire",

			Domain_ID: || {
				<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::ID
			},

			Version: || {
				<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::VERSION
			},

			Run: Run_CommandWire,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::CommandWire::Derive::Domain>(
					Root,
					Machine,
					&crate::CommandWire::Derive::Input::New(Root),
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::CommandWire::Derive::Domain>(
					Root,
					Machine,
					&crate::CommandWire::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.TestBuildContract",

			Domain_ID: || crate::Derivation::TestBuild::Domain_ID,

			Version: || crate::Derivation::TestBuild::Domain_Version,

			Run: Run_TestBuildContract,

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::TestBuild::Domain>(
					Root,
					Machine,
					&crate::Derivation::TestBuild::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			// Build-only artifact: the certificate is emitted per test build
			// under Target/land-test and never checked in, so the generic
			// repository freshness check has nothing committed to compare
			// against. `Machine::Check` still works for a concrete input.
			Check: |_Machine, _Root| Ok(Vec::new()),
		},
		Behavior {
			ID: "Maintain.DecisionPolicy",

			Domain_ID: || ::DecisionPolicy::Derive::Domain::ID,

			Version: || ::DecisionPolicy::Derive::Domain::VERSION,

			Run: Run_DecisionPolicy,

			// Emit writes the typed TypeScript/Rust projections and publishes
			// the same decisions as typed `Derived::DecisionPolicy` rows into
			// `Target/Knowledge.redb`, so the build's catalog emit loop
			// populates the derived-knowledge store too. `Publish_To` takes
			// the memoized typed output instead of deriving a second time.
			Emit: |Machine, Root| {
				let Emitted = Emit_Domain::<::DecisionPolicy::Derive::Domain>(
					Root,
					Machine,
					&::DecisionPolicy::Derive::Input::New(Root),
				)?;

				let Outcome = Machine
					.Derive::<::DecisionPolicy::Derive::Domain>(
						&::DecisionPolicy::Derive::Input::New(Root),
					)?;

				::DecisionPolicy::Rows::Publish_To(
					&Root
						.join(Common::Profile::Layout::Build::StoreFile::Const),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.DecisionPolicy", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<::DecisionPolicy::Derive::Domain>(
					Root,
					Machine,
					&::DecisionPolicy::Derive::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.StateAuthority",

			Domain_ID: || ::StateAuthority::Domain::ID,

			Version: || ::StateAuthority::Domain::VERSION,

			Run: Run_StateAuthority,

			// Emit writes the typed TypeScript projection and publishes the
			// same derived rows into `Target/Knowledge.redb`, so the build's
			// catalog emit loop populates the derived-knowledge store too.
			// `Publish_To` takes the memoized typed output instead of deriving
			// a second time.
			Emit: |Machine, Root| {
				let Emitted = Emit_Domain::<::StateAuthority::Domain>(
					Root,
					Machine,
					&::StateAuthority::Input::New(Root),
				)?;

				let Outcome = Machine.Derive::<::StateAuthority::Domain>(
					&::StateAuthority::Input::New(Root),
				)?;

				::StateAuthority::Publish_To(
					&Root
						.join(Common::Profile::Layout::Build::StoreFile::Const),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.StateAuthority", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<::StateAuthority::Domain>(
					Root,
					Machine,
					&::StateAuthority::Input::New(Root),
				)
			},
		},
		Behavior {
			ID: "Maintain.Ownership",

			Domain_ID: || crate::Ownership::Contract::Domain_ID,

			Version: || crate::Ownership::Contract::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Ownership::Domain::Domain>(
						&crate::Ownership::Domain::Input {
							Root: Root.to_path_buf(),
						},
					)?;

				Ok(Outcome.Certificate)
			},

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Ownership::Domain::Domain>(
					Root,
					Machine,
					&crate::Ownership::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Ownership::Domain::Domain>(
					Root,
					Machine,
					&crate::Ownership::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.WorkspaceTopology",

			Domain_ID: || ::WorkspaceTopology::Contract::Domain_ID,

			Version: || ::WorkspaceTopology::Contract::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<::WorkspaceTopology::Domain::Domain>(
						&::WorkspaceTopology::Domain::Input {
							Root: Root.to_path_buf(),
						},
					)?;

				Ok(Outcome.Certificate)
			},

			Emit: |Machine, Root| {
				Emit_Domain::<::WorkspaceTopology::Domain::Domain>(
					Root,
					Machine,
					&::WorkspaceTopology::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<::WorkspaceTopology::Domain::Domain>(
					Root,
					Machine,
					&::WorkspaceTopology::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.SelfSolution",

			Domain_ID: || crate::Derivation::SelfSolution::Domain_ID,

			Version: || crate::Derivation::SelfSolution::Domain_Version,

			Run: Run_SelfSolution,

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::Derivation::SelfSolution::Domain>(
						Root,
						Machine,
						&crate::Derivation::SelfSolution::Input {
							Root: Root.to_path_buf(),
						},
					)?;

				let Outcome = Machine
					.Derive::<crate::Derivation::SelfSolution::Domain>(
						&crate::Derivation::SelfSolution::Input {
							Root: Root.to_path_buf(),
						},
					)?;

				crate::Derivation::SelfSolution::Publish(
					&Root
						.join(Common::Profile::Layout::Build::StoreFile::Const),
					&Outcome.Value,
				)
				.map_err(|Why| Error::Fn("Maintain.SelfSolution", Why))?;

				Ok(Emitted)
			},

			// Build-only certificate under Target/SelfSolution: nothing is
			// checked in, so the generic repository freshness check is a no-op
			// and Machine::Check still works for a concrete input.
			Check: |_Machine, _Root| Ok(Vec::new()),
		},
		Behavior {
			ID: "Maintain.Functionality",

			Domain_ID: || crate::Derivation::Functionality::Domain_ID,

			Version: || crate::Derivation::Functionality::Domain_Version,

			Run: Run_Functionality,

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::Derivation::Functionality::Domain>(
						Root,
						Machine,
						&crate::Derivation::Functionality::Input {
							Root: Root.to_path_buf(),
						},
					)?;

				let Store_Path =
					Root.join(Common::Profile::Layout::Build::StoreFile::Const);

				crate::Derivation::Functionality::Publish(&Store_Path)
					.map_err(|Why| Error::Fn("Maintain.Functionality", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::Functionality::Domain>(
					Root,
					Machine,
					&crate::Derivation::Functionality::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.GroveAPIBridge",

			Domain_ID: || crate::Derivation::GroveAPIBridge::Domain_ID,

			Version: || crate::Derivation::GroveAPIBridge::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Derivation::GroveAPIBridge::Domain>(
					&crate::Derivation::GroveAPIBridge::Input {
						Root: Root.to_path_buf(),
					},
				)?;

				Ok(Outcome.Certificate)
			},

			Emit: |Machine, Root| {
				Emit_Domain::<crate::Derivation::GroveAPIBridge::Domain>(
					Root,
					Machine,
					&crate::Derivation::GroveAPIBridge::Input {
						Root: Root.to_path_buf(),
					},
				)
			},

			Check: |Machine, Root| {
				Check_Domain::<crate::Derivation::GroveAPIBridge::Domain>(
					Root,
					Machine,
					&crate::Derivation::GroveAPIBridge::Input {
						Root: Root.to_path_buf(),
					},
				)
			},
		},
		Behavior {
			ID: "Maintain.SourceInventory",

			Domain_ID: || crate::Derivation::SourceInventory::Domain_ID,

			Version: || crate::Derivation::SourceInventory::Domain_Version,

			Run: |Machine, Root| {
				let Outcome = Machine
					.Derive::<crate::Derivation::SourceInventory::Domain>(
						&crate::Derivation::SourceInventory::Input::New(
							Root.to_path_buf(),
						),
					)?;

				Ok(Outcome.Certificate)
			},

			Emit: |Machine, Root| {
				let Emitted =
					Emit_Domain::<crate::Derivation::SourceInventory::Domain>(
						Root,
						Machine,
						&crate::Derivation::SourceInventory::Input::New(
							Root.to_path_buf(),
						),
					)?;

				crate::Derivation::SourceInventory::Publish(Root)
					.map_err(|Why| Error::Fn("Maintain.SourceInventory", Why))?;

				Ok(Emitted)
			},

			Check: |Machine, Root| {
				let mut Stale =
					Check_Domain::<crate::Derivation::SourceInventory::Domain>(
						Root,
						Machine,
						&crate::Derivation::SourceInventory::Input::New(
							Root.to_path_buf(),
						),
					)?;

				if let Err(Why) = crate::Derivation::SourceInventory::Check(Root) {
					Stale.push(Why);
				}

				Ok(Stale)
			},
		},
	]
}

fn Run_FactKeys(Machine: &Machine, Root: &Path) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<::DeriveFactKeys::FactKeys::Domain::Domain>(
			&::DeriveFactKeys::FactKeys::Domain::Input {
				Root: Root.to_path_buf(),
			},
		)?;

	Ok(Outcome.Certificate)
}

fn Run_KnowledgeDCE(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::KnowledgeDCE::Domain>(
		&crate::Derivation::KnowledgeDCE::Input::New(Root.to_path_buf()),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_ServiceGraph(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::ServiceGraph::Domain>(
		&::ServiceGraph::Derive::Input {
			Root: Root.to_path_buf(),
			Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureMatrix(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureMatrix::Derive::Domain>(
		&crate::FeatureMatrix::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureCore(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureCore::Derive::Domain>(
		&crate::FeatureCore::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureCoverage(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureCoverage::Derive::Domain>(
		&crate::FeatureCoverage::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_FeatureConformance(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::FeatureConformance::Derive::Domain>(
		&crate::FeatureConformance::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_PlatformFreeze(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<Store::Build::Freeze::Platform::Derivation::PlatformFreeze>(
		&Store::Build::Freeze::Platform::Derivation::Input {
			Root: Root.to_path_buf(),
			Variant: "default".to_string(),
			Env: BBTreeMap::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_TauriSurface(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::TauriSurfaceDomain>(
		&crate::Tools::Derive::TauriSurfaceInput { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_BuildConfig(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<crate::Tools::Derive::BuildConfigurationDomain>(
			&crate::Tools::Derive::BuildConfigurationInput {
				Root: Root.to_path_buf(),
			},
		)?;

	Ok(Outcome.Certificate)
}

fn Run_NLS(Machine: &Machine, Root: &Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::NLSDomain>(
		&crate::Tools::Derive::NLSInput {
			Root: Root.to_path_buf(),
			Locale: None,
			Directories: Vec::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

fn Run_Provenance(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Provenance::Domain::Domain>(
		&crate::Provenance::Domain::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_RestFacts(Machine: &Machine, Root: &Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::RestFacts::Domain>(
		&crate::Derivation::RestFacts::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_ContributionGraph(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::ContributionGraph::Derive::Domain>(
		&crate::ContributionGraph::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_LanguageAssociations(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<crate::LanguageAssociations::Derive::Domain>(
			&crate::LanguageAssociations::Derive::Input::New(Root),
		)?;

	Ok(Outcome.Certificate)
}

fn Run_AssetTables(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::AssetTables::Derive::Domain>(
		&crate::AssetTables::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_CommandWire(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::CommandWire::Derive::Domain>(
		&crate::CommandWire::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_Conformance(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::Conformance::Domain>(
		&crate::Derivation::Conformance::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_DecisionPolicy(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<::DecisionPolicy::Derive::Domain>(
		&::DecisionPolicy::Derive::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_StateAuthority(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<::StateAuthority::Domain>(
		&::StateAuthority::Input::New(Root),
	)?;

	Ok(Outcome.Certificate)
}

fn Run_TestBuildContract(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::TestBuild::Domain>(
		&crate::Derivation::TestBuild::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_SelfSolution(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::SelfSolution::Domain>(
		&crate::Derivation::SelfSolution::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_Functionality(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::Functionality::Domain>(
		&crate::Derivation::Functionality::Input { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

/// Shared emit body: write-if-changed through the engine, returning the
/// per-artifact report.
fn Emit_Domain<D: Hosted::Derivation::Domain>(
	Root: &Path,

	Machine: &Machine,

	Input: &D::Input,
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
				&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
					("stage", "maintain-derivation"),
					("machine", Machine.Version()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				Root,
				&Identity,
				|Outputs| {
					Hosted::Derivation::Verify_Stage_Outputs::<D>(
						Root,
						Input,
						&Derived.Value,
						Outputs,
					)
				},
			);

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					// Identity rows name the derived output, not an artifact
					// path; only file rows reconstruct emitted paths.
					let Emitted = Marker
						.Outputs
						.iter()
						.filter(|Each| {
							Hosted::Derivation::Output_Identity_Domain(&Each.At)
								.is_none()
						})
						.map(|Each| {
							Emitted {
								Path: match Path::new(&Each.At).is_absolute() {
									true => PathBuf::from(&Each.At),

									false => Root.join(&Each.At),
								},

								Changed: false,
							}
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

				Hosted::Stage::Cache::Probe::Miss {
					Cache: Probed_Cache,
					Why: Probed_Why,
				} => {
					let Outcome = Machine.Emit::<D>(Input);

					let mut Output_Digest = None;

					let mut Cache = Probed_Cache;

					let mut Why = Probed_Why;

					if let Ok(Emission) = &Outcome {
						// Record every emitted artifact path, with an empty
						// digest when the file cannot be digested: omitting a
						// path would let a partial emission become a hit.
						// A zero-artifact derivation records its verified
						// output digest row instead of an empty list, so the
						// marker can only hit when the freshly derived value
						// still matches. A domain with neither artifacts nor
						// a verifiable output identity stays uncached.
						let Outputs:Vec<Hosted::Stage::Cache::Output> =
							match Emission.Emitted.is_empty() {
								true => {
									Hosted::Derivation::Output_Identity_Row::<D>(
										&Emission.Value,
									)
									.into_iter()
									.collect()
								},

								false => Emission
									.Emitted
									.iter()
									.map(|Each| {
										Hosted::Stage::Cache::Output {
											At:Hosted::Path::Relative::Fn(Root, &Each.Path)
												.unwrap_or_else(|| {
													Each
														.Path
														.to_string_lossy()
														.into_owned()
												}),

											Digest:Hosted::Digest::File::Fn(
												&Each.Path,
											)
											.unwrap_or_default(),
										}
									})
									.collect(),
							};

						if Outputs.is_empty() {
							Cache = Hosted::Stage::Cache_Status::Uncached;

							Why = Hosted::Stage::Why_Rebuilt::Always_Run;
						} else {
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
fn Check_Domain<D: Hosted::Derivation::Domain>(
	Root: &Path,

	Machine: &Machine,

	Input: &D::Input,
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
				&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
					("stage", "maintain-derivation"),
					("machine", Machine.Version()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Probe =
				Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					Hosted::Derivation::Verify_Stage_Outputs::<D>(
						Root,
						Input,
						&Derived.Value,
						Outputs,
					)
				});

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

				Hosted::Stage::Cache::Probe::Miss {
					Cache: Probed_Cache,
					Why: Probed_Why,
				} => {
					let Artifacts = D::Artifacts(Input, &Derived.Value);

					let Identity_Row = Hosted::Derivation::Output_Identity_Row::<
						D,
					>(&Derived.Value);

					let Emitted =
						Hosted::Derivation::Drift::Artifact::Check_Artifacts::Fn(&Artifacts);

					let Changed = Emitted.iter().any(|Each| Each.Changed);

					let Output = match &Identity_Row {
						Some(Row)
							if Artifacts.is_empty()
								&& Derived.Certificate.Outputs.is_empty() =>
						{
							Hosted::Stage::Cache::Digest_Outputs(
								std::slice::from_ref(Row),
							)
						},

						_ => {
							match Derived.Certificate.Outputs.is_empty() {
								true => {
									Hosted::Stage::Digest_Text(
										Derived.Key.As_Str(),
									)
								},

								false => {
									Hosted::Stage::Digest_Rows(
										&Derived.Certificate.Outputs,
									)
								},
							}
						},
					};

					let (Cache, Why) =
						match Artifacts.is_empty() && Identity_Row.is_none() {
							true => {
								(
									Hosted::Stage::Cache_Status::Uncached,
									Hosted::Stage::Why_Rebuilt::Always_Run,
								)
							},

							false => (Probed_Cache, Probed_Why),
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
		&format!("{}.Check", D::ID),
		"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// Fallback used when a registry derivation has no behaviour adapter yet.
fn Missing_Run(_Machine: &Machine, _Root: &Path) -> Result<Certificate, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Run behavior registered for this derivation"),
	))
}

fn Missing_Emit(
	_Machine: &Machine,

	_Root: &Path,
) -> Result<Vec<Emitted>, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Emit behavior registered for this derivation"),
	))
}

fn Missing_Check(
	_Machine: &Machine,

	_Root: &Path,
) -> Result<Vec<String>, Error> {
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

	::GeneratorRegistry::Derivation::Derivations::Fn()
		.iter()
		.map(|Row| {
			let Found = Behaviors
				.iter()
				.find(|Each| Each.ID == Row.ID)
				.copied()
				.unwrap_or(Behavior {
					ID: Row.ID,
					Domain_ID: Missing_Domain_ID,
					Version: Missing_Version,
					Run: Missing_Run,
					Emit: Missing_Emit,
					Check: Missing_Check,
				});

			Entry {
				ID: Row.ID,
				Version: Row.Version,
				Description: Row.Description,
				Ledger: Row.Ledger,
				Run: Found.Run,
				Emit: Found.Emit,
				Check: Found.Check,
			}
		})
		.collect()
}

/// The implemented domain ids and versions of every behavior adapter, for
/// `Registry::Drift::Validate::Fn()` drift checks.
pub fn Behavior_Domain_IDs() -> Vec<(&'static str, &'static str, &'static str)>
{
	Behaviors()
		.into_iter()
		.map(|Each| (Each.ID, (Each.Domain_ID)(), (Each.Version)()))
		.collect()
}

/// Compare the published `DerivedGenerationRegistry` rows with the typed
/// registry tables; delegates to the strict registry check. Read-only.
pub fn Ledger_Findings(Root: &Path) -> Vec<Finding> {
	crate::Registry::Drift::Findings::Fn(Root)
}

/// Structural and cross-table validation of the registry; delegates to
/// `Registry::Drift::Validate::Fn()`.
pub fn Validate() -> Vec<Finding> { crate::Registry::Drift::Validate::Fn() }

pub fn Run_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Certificate, Error>)> {
	// Every `Run` is a pure `Machine::Derive` over the thread-safe shared
	// machine (short-lived locks around memo/stats/store records, never held
	// across domain compute), so the domains run concurrently on the shared
	// Maintain rayon pool and settle in catalog order.
	let Entries = All();

	let Settled: Vec<(&'static str, Result<Certificate, Error>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Entries, |Entry| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((
				Entry.ID,
				(Entry.Run)(Machine, Root),
			))
		})
		.unwrap_or_else(|_| {
			Entries
				.iter()
				.map(|Entry| (Entry.ID, (Entry.Run)(Machine, Root)))
				.collect()
		});

	Settled
}

/// Look up one registered row by its stable domain id.
pub fn Find(ID: &str) -> Option<Entry> {
	All().into_iter().find(|Each| Each.ID == ID)
}

/// Derive every registered domain and write each domain's artifacts
/// write-if-changed through `Machine::Emit`. Stays sequential: several
/// domains publish typed rows to the single-writer store and emit into shared
/// generated trees, so concurrent writes would contend on the store writer
/// lock and artifact paths.
pub fn Emit_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<Emitted>, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.ID, (Entry.Emit)(Machine, Root)))
		.collect()
}

/// Derive every registered domain and report stale or missing artifact paths
/// without writing anything.
pub fn Check_All(
	Machine: &Machine,

	Root: &Path,
) -> Vec<(&'static str, Result<Vec<String>, Error>)> {
	// A Check is read-only: the shared machine's `Facts::Prelude` must verify
	// facts and refuse stale ones, never auto-regenerate them. The guard is
	// thread-local, so every parallel worker enters it itself; the checks are
	// pure reads over the thread-safe machine and settle in catalog order.
	let _Read_Only = ::Facts::Read_Only::Enter();

	let Entries = All();

	let Settled: Vec<(&'static str, Result<Vec<String>, Error>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Entries, |Entry| {
			let _Read_Only = ::Facts::Read_Only::Enter();

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((
				Entry.ID,
				(Entry.Check)(Machine, Root),
			))
		})
		.unwrap_or_else(|_| {
			Entries
				.iter()
				.map(|Entry| (Entry.ID, (Entry.Check)(Machine, Root)))
				.collect()
		});

	Settled
}

/// Emit one registered domain by id; `None` when the id is not registered.
pub fn Emit_One(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<Emitted>, Error>> {
	Find(ID).map(|Entry| (Entry.Emit)(Machine, Root))
}

/// Check one registered domain by id; `None` when the id is not registered.
pub fn Check_One(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<String>, Error>> {
	// A Check is read-only: see `Check_All`.
	let _Read_Only = ::Facts::Read_Only::Enter();

	Find(ID).map(|Entry| (Entry.Check)(Machine, Root))
}

/// Convenience root type for callers that hold a repository path.
pub fn Root(Path: &Path) -> PathBuf { Path.to_path_buf() }

#[cfg(test)]
mod Test {
	use std::{
		path::{Path, PathBuf},
		sync::{
			Mutex,
			atomic::{AtomicUsize, Ordering},
		},
	};

	use Hosted::Derivation::{
		Artifact,
		Context,
		Domain as Derivation_Domain,
		Error,
		Fingerprint,
		Machine,
	};

	static STAGE_LOCK: Mutex<()> = Mutex::new(());

	static CAPTURED: Mutex<Vec<Hosted::Stage::Record>> = Mutex::new(Vec::new());

	fn Capture(Record: &Hosted::Stage::Record) {
		CAPTURED
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.push(Record.clone());
	}

	struct Capture_Guard {
		Previous: Option<Hosted::Stage::Sink>,
	}

	impl Capture_Guard {
		fn Install() -> Self {
			let Previous = Hosted::Stage::Current_Sink();

			Hosted::Stage::Set_Sink(Some(Capture));

			Capture_Guard { Previous }
		}
	}

	impl Drop for Capture_Guard {
		fn drop(&mut self) { Hosted::Stage::Set_Sink(self.Previous); }
	}

	fn Captured_Stage(Stage: &str) -> Hosted::Stage::Record {
		CAPTURED
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.iter()
			.rev()
			.find(|Each| Each.Stage == Stage)
			.cloned()
			.unwrap_or_else(|| panic!("stage record {Stage} missing"))
	}

	struct ZeroDomain;

	#[derive(Clone)]
	struct ZeroInput {
		Source: String,
	}

	#[derive(Clone, Debug, PartialEq, Eq)]
	struct ZeroOutput {
		Value: String,
	}

	impl Derivation_Domain for ZeroDomain {
		type Input = ZeroInput;

		type Output = ZeroOutput;

		const ID: &'static str = "Maintain.Test.ZeroArtifact";

		const VERSION: &'static str = "1";

		fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
			let mut Fp = Fingerprint::New();

			Fp.Text(Self::ID);

			Fp.Text(Self::VERSION);

			Fp.Text(&Input.Source);

			Ok(Fp)
		}

		fn Derive(
			Input: &Self::Input,

			_Context: &Context<'_>,
		) -> Result<Self::Output, Error> {
			Ok(ZeroOutput { Value: Input.Source.to_uppercase() })
		}

		fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
			Some(Output.Value.as_bytes().to_vec())
		}

		fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
			String::from_utf8(Bytes.to_vec())
				.ok()
				.map(|Value| ZeroOutput { Value })
		}
	}

	struct DriftDomain;

	#[derive(Clone)]
	struct DriftInput {
		File: PathBuf,
	}

	#[derive(Clone, Debug, PartialEq, Eq)]
	struct DriftOutput {
		Value: String,
	}

	impl Derivation_Domain for DriftDomain {
		type Input = DriftInput;

		type Output = DriftOutput;

		const ID: &'static str = "Maintain.Test.DriftZeroArtifact";

		const VERSION: &'static str = "1";

		fn Fingerprint(_Input: &Self::Input) -> Result<Fingerprint, Error> {
			let mut Fp = Fingerprint::New();

			Fp.Text(Self::ID);

			Fp.Text(Self::VERSION);

			Ok(Fp)
		}

		fn Derive(
			Input: &Self::Input,

			_Context: &Context<'_>,
		) -> Result<Self::Output, Error> {
			let Value = Hosted::Scan::File::Text(&Input.File)
				.map_err(|Why| Error::Fn(Self::ID, Why.to_string()))?;

			Ok(DriftOutput { Value: Value.trim().to_string() })
		}

		fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
			Some(Output.Value.as_bytes().to_vec())
		}

		fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
			String::from_utf8(Bytes.to_vec())
				.ok()
				.map(|Value| DriftOutput { Value })
		}
	}

	struct OpaqueDomain;

	impl Derivation_Domain for OpaqueDomain {
		type Input = String;

		type Output = usize;

		const ID: &'static str = "Maintain.Test.OpaqueZeroArtifact";

		const VERSION: &'static str = "1";

		fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
			let mut Fp = Fingerprint::New();

			Fp.Text(Self::ID);

			Fp.Text(Self::VERSION);

			Fp.Text(Input);

			Ok(Fp)
		}

		fn Derive(
			_Input: &Self::Input,

			_Context: &Context<'_>,
		) -> Result<Self::Output, Error> {
			Ok(1)
		}
	}

	struct ConditionalDomain;

	#[derive(Clone)]
	struct ConditionalInput {
		Root: PathBuf,

		Emit: bool,
	}

	impl Derivation_Domain for ConditionalDomain {
		type Input = ConditionalInput;

		type Output = String;

		const ID: &'static str = "Maintain.Test.ConditionalZeroArtifact";

		const VERSION: &'static str = "1";

		fn Fingerprint(_Input: &Self::Input) -> Result<Fingerprint, Error> {
			let mut Fp = Fingerprint::New();

			Fp.Text(Self::ID);

			Fp.Text(Self::VERSION);

			Ok(Fp)
		}

		fn Derive(
			_Input: &Self::Input,

			_Context: &Context<'_>,
		) -> Result<Self::Output, Error> {
			Ok(String::from("conditional"))
		}

		fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
			Some(Output.as_bytes().to_vec())
		}

		fn Artifacts(
			Input: &Self::Input,

			Output: &Self::Output,
		) -> Vec<Artifact> {
			match Input.Emit {
				true => {
					vec![Artifact::New(
						Input.Root.join("conditional.txt"),
						Output.clone(),
					)]
				},

				false => Vec::new(),
			}
		}
	}

	fn Identity_For<D: Derivation_Domain>(
		Derived: &Hosted::Derivation::Outcome<D::Output>,

		Machine: &Machine,
	) -> Hosted::Stage::Cache::Identity {
		Hosted::Stage::Cache::Identity::New(
			"maintain-derivation",
			D::ID,
			&format!("{}@{}", D::ID, D::VERSION),
		)
		.With_Input(&Derived.Key.0)
		.With_Configuration(
			&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
				("stage", "maintain-derivation"),
				("machine", Machine.Version()),
			]),
		)
	}

	fn Read_Marker<D: Derivation_Domain>(
		Root: &Path,

		Input: &D::Input,
	) -> Hosted::Stage::Cache::Marker {
		let Machine = Machine::New();

		let Derived = Machine.Derive::<D>(Input).expect("derive for marker");

		let Identity = Identity_For::<D>(&Derived, &Machine);

		let Key = Identity.Key().expect("identity key");

		match Hosted::Stage::Cache::Manager_Of(Root)
			.Read::<Hosted::Stage::Cache::Marker>(&Key)
		{
			Hosted::Cache::Manager::Read::Hit(Marker) => Marker,

			_ => panic!("stage marker missing for {}", D::ID),
		}
	}

	struct Temp {
		Root: PathBuf,
	}

	impl Temp {
		fn Create(Label: &str) -> Self {
			static NEXT: AtomicUsize = AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-derivation-stage-cache-{Label}-{}-{}",
				std::process::id(),
				NEXT.fetch_add(1, Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(Root.join("Target")).expect("temp target");

			Temp { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	#[test]
	fn ZeroArtifactEmitRecordsVerifiedIdentityAndHitsWhenUnchanged() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("zero-hit");

		let Root = &Temp.Root;

		let Input = ZeroInput { Source: String::from("alpha") };

		let First =
			super::Emit_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
				.expect("first emit");

		assert!(First.is_empty());

		let Derived =
			Machine::New().Derive::<ZeroDomain>(&Input).expect("derive");

		let Expected = Hosted::Derivation::Output_Identity_Row::<ZeroDomain>(
			&Derived.Value,
		)
		.expect("identity row");

		let Marker = Read_Marker::<ZeroDomain>(Root, &Input);

		assert_eq!(Marker.Outputs, vec![Expected.clone()]);

		assert_eq!(
			Marker.Output_Digest,
			Hosted::Stage::Cache::Digest_Outputs(&[Expected])
		);

		let First_Record = Captured_Stage(ZeroDomain::ID);

		assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(First_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

		assert_eq!(
			First_Record.Output_Digest,
			Some(Marker.Output_Digest.clone())
		);

		assert!(First_Record.Success);

		let Second =
			super::Emit_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
				.expect("second emit");

		assert!(Second.is_empty());

		let Second_Record = Captured_Stage(ZeroDomain::ID);

		assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Second_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);

		assert_eq!(Second_Record.Output_Digest, Some(Marker.Output_Digest));
	}

	#[test]
	fn ZeroArtifactOutputDriftWithSameKeyMissesAndHeals() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("zero-drift");

		let Root = &Temp.Root;

		let File = Root.join("drift.txt");

		std::fs::write(&File, b"alpha").expect("write drift source");

		let Input = DriftInput { File: File.clone() };

		let First =
			super::Emit_Domain::<DriftDomain>(Root, &Machine::New(), &Input)
				.expect("first emit");

		assert!(First.is_empty());

		let Alpha_Marker = Read_Marker::<DriftDomain>(Root, &Input);

		assert_eq!(Alpha_Marker.Outputs.len(), 1);

		assert_eq!(
			Alpha_Marker.Outputs[0].At,
			Hosted::Derivation::Output_Identity_At(DriftDomain::ID)
		);

		let Second =
			super::Emit_Domain::<DriftDomain>(Root, &Machine::New(), &Input)
				.expect("second emit");

		assert!(Second.is_empty());

		let Second_Record = Captured_Stage(DriftDomain::ID);

		assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Second_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);

		// The fingerprint omits the file, so the content address stays the
		// same while the typed output changes: the recorded identity row
		// cannot hide the drift.
		std::fs::write(&File, b"beta").expect("drift source");

		let Drifted =
			super::Emit_Domain::<DriftDomain>(Root, &Machine::New(), &Input)
				.expect("drifted emit");

		assert!(Drifted.is_empty());

		let Drifted_Record = Captured_Stage(DriftDomain::ID);

		assert_eq!(Drifted_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Drifted_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Changed
		);

		let Beta_Marker = Read_Marker::<DriftDomain>(Root, &Input);

		assert_ne!(
			Beta_Marker.Outputs[0].Digest,
			Alpha_Marker.Outputs[0].Digest
		);

		assert_eq!(
			Beta_Marker.Outputs[0].Digest,
			Hosted::Derivation::Digest_Output::<DriftDomain>(&DriftOutput {
				Value: String::from("beta")
			})
			.expect("beta identity")
		);

		let Healed =
			super::Emit_Domain::<DriftDomain>(Root, &Machine::New(), &Input)
				.expect("healed emit");

		assert!(Healed.is_empty());

		assert_eq!(
			Captured_Stage(DriftDomain::ID).Cache,
			Hosted::Stage::Cache_Status::Hit
		);
	}

	#[test]
	fn ZeroArtifactWithoutOutputIdentityStaysUncached() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("opaque");

		let Root = &Temp.Root;

		let Input = String::from("opaque");

		let First =
			super::Emit_Domain::<OpaqueDomain>(Root, &Machine::New(), &Input)
				.expect("first emit");

		assert!(First.is_empty());

		let First_Record = Captured_Stage(OpaqueDomain::ID);

		assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

		assert_eq!(
			First_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Always_Run
		);

		assert_eq!(First_Record.Output_Digest, None);

		let Machine = Machine::New();

		let Derived = Machine.Derive::<OpaqueDomain>(&Input).expect("derive");

		let Identity = Identity_For::<OpaqueDomain>(&Derived, &Machine);

		let Key = Identity.Key().expect("identity key");

		assert!(matches!(
			Hosted::Stage::Cache::Manager_Of(Root)
				.Read::<Hosted::Stage::Cache::Marker>(&Key),
			Hosted::Cache::Manager::Read::Miss
		));

		let Second =
			super::Emit_Domain::<OpaqueDomain>(Root, &Machine::New(), &Input)
				.expect("second emit");

		assert!(Second.is_empty());

		let Second_Record = Captured_Stage(OpaqueDomain::ID);

		assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

		assert_eq!(
			Second_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Always_Run
		);
	}

	#[test]
	fn PoisonedIdentityMarkerCannotHitAndEmitHealsIt() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("poison");

		let Root = &Temp.Root;

		let Input = ZeroInput { Source: String::from("alpha") };

		let Machine = Machine::New();

		let Derived = Machine.Derive::<ZeroDomain>(&Input).expect("derive");

		let Identity = Identity_For::<ZeroDomain>(&Derived, &Machine);

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Poisoned = Hosted::Stage::Cache::Output {
			At: Hosted::Derivation::Output_Identity_At(ZeroDomain::ID),

			Digest: Hosted::Digest::Bytes::Fn(b"poisoned"),
		};

		let Digest = Hosted::Stage::Cache::Digest_Outputs(&[Poisoned.clone()]);

		let Marker = Hosted::Stage::Cache::Marker::New(
			ZeroDomain::ID,
			&Identity,
			&Digest,
			vec![Poisoned],
		);

		assert!(Hosted::Stage::Cache::Record(
			&Manager, Root, &Identity, &Marker
		));

		let Emitted =
			super::Emit_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
				.expect("emit after poison");

		assert!(Emitted.is_empty());

		let Record = Captured_Stage(ZeroDomain::ID);

		assert_eq!(Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Changed
		);

		let Healed = Read_Marker::<ZeroDomain>(Root, &Input);

		assert_eq!(
			Healed.Outputs,
			vec![
				Hosted::Derivation::Output_Identity_Row::<ZeroDomain>(
					&Derived.Value
				)
				.expect("identity row")
			]
		);
	}

	#[test]
	fn ConditionalArtifactsCannotBeHiddenByIdentityOnlyMarker() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("conditional");

		let Root = &Temp.Root;

		let Quiet = ConditionalInput { Root: Root.clone(), Emit: false };

		let First = super::Emit_Domain::<ConditionalDomain>(
			Root,
			&Machine::New(),
			&Quiet,
		)
		.expect("quiet emit");

		assert!(First.is_empty());

		let Marker = Read_Marker::<ConditionalDomain>(Root, &Quiet);

		assert_eq!(Marker.Outputs.len(), 1);

		assert_eq!(
			Marker.Outputs[0].At,
			Hosted::Derivation::Output_Identity_At(ConditionalDomain::ID)
		);

		// The same content address now declares an artifact: the identity-only
		// marker must miss and the artifact must be written.
		let Loud = ConditionalInput { Root: Root.clone(), Emit: true };

		let Second = super::Emit_Domain::<ConditionalDomain>(
			Root,
			&Machine::New(),
			&Loud,
		)
		.expect("loud emit");

		assert_eq!(Second.len(), 1);

		assert_eq!(Second[0].Path, Root.join("conditional.txt"));

		assert!(Second[0].Changed);

		assert_eq!(
			std::fs::read_to_string(Root.join("conditional.txt"))
				.expect("artifact"),
			"conditional"
		);

		let Second_Record = Captured_Stage(ConditionalDomain::ID);

		assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Second_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Changed
		);

		let Marker = Read_Marker::<ConditionalDomain>(Root, &Loud);

		assert_eq!(Marker.Outputs.len(), 1);

		assert_eq!(Marker.Outputs[0].At, "conditional.txt");

		let Third = super::Emit_Domain::<ConditionalDomain>(
			Root,
			&Machine::New(),
			&Loud,
		)
		.expect("cached emit");

		assert_eq!(Third.len(), 1);

		assert!(!Third[0].Changed);

		let Third_Record = Captured_Stage(ConditionalDomain::ID);

		assert_eq!(Third_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Third_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);
	}

	#[test]
	fn CheckZeroArtifactUsesVerifiedIdentityAndNeverWritesMarkers() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("zero-check");

		let Root = &Temp.Root;

		let Input = ZeroInput { Source: String::from("alpha") };

		let Cold =
			super::Check_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
				.expect("cold check");

		assert!(Cold.is_empty());

		let Check_Stage = format!("{}.Check", ZeroDomain::ID);

		let Cold_Record = Captured_Stage(&Check_Stage);

		assert_eq!(Cold_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(Cold_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

		let Machine = Machine::New();

		let Derived = Machine.Derive::<ZeroDomain>(&Input).expect("derive");

		let Identity = Identity_For::<ZeroDomain>(&Derived, &Machine);

		let Key = Identity.Key().expect("identity key");

		assert!(matches!(
			Hosted::Stage::Cache::Manager_Of(Root)
				.Read::<Hosted::Stage::Cache::Marker>(&Key),
			Hosted::Cache::Manager::Read::Miss
		));

		let _ = super::Emit_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
			.expect("emit");

		let Warm =
			super::Check_Domain::<ZeroDomain>(Root, &Machine::New(), &Input)
				.expect("warm check");

		assert!(Warm.is_empty());

		let Warm_Record = Captured_Stage(&Check_Stage);

		assert_eq!(Warm_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Warm_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);

		let Marker = Read_Marker::<ZeroDomain>(Root, &Input);

		assert_eq!(Warm_Record.Output_Digest, Some(Marker.Output_Digest));

		let Opaque = super::Check_Domain::<OpaqueDomain>(
			Root,
			&Machine::New(),
			&String::from("opaque"),
		)
		.expect("opaque check");

		assert!(Opaque.is_empty());

		let Opaque_Record =
			Captured_Stage(&format!("{}.Check", OpaqueDomain::ID));

		assert_eq!(Opaque_Record.Cache, Hosted::Stage::Cache_Status::Uncached);

		assert_eq!(
			Opaque_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Always_Run
		);
	}

	struct FileArtifactDomain;

	#[derive(Clone)]
	struct FileArtifactInput {
		Root: PathBuf,

		Source: PathBuf,
	}

	#[derive(Clone, Debug, PartialEq, Eq)]
	struct FileArtifactOutput {
		Value: String,
	}

	impl Derivation_Domain for FileArtifactDomain {
		type Input = FileArtifactInput;

		type Output = FileArtifactOutput;

		const ID: &'static str = "Maintain.Test.FileArtifact";

		const VERSION: &'static str = "1";

		fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
			let mut Fp = Fingerprint::New();

			Fp.Text(Self::ID);

			Fp.Text(Self::VERSION);

			Fp.Path(&Input.Source)?;

			Ok(Fp)
		}

		fn Derive(
			Input: &Self::Input,

			_Context: &Context<'_>,
		) -> Result<Self::Output, Error> {
			let Value = Hosted::Scan::File::Text(&Input.Source)
				.map_err(|Why| Error::Fn(Self::ID, Why.to_string()))?;

			Ok(FileArtifactOutput { Value: Value.trim().to_string() })
		}

		fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
			Some(Output.Value.as_bytes().to_vec())
		}

		fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
			String::from_utf8(Bytes.to_vec())
				.ok()
				.map(|Value| FileArtifactOutput { Value })
		}

		fn Artifacts(
			Input: &Self::Input,

			Output: &Self::Output,
		) -> Vec<Artifact> {
			vec![Artifact::New(
				Input.Root.join("file-artifact.txt"),
				Output.Value.clone(),
			)]
		}
	}

	fn File_Artifact_Marker_Output(At: &Path) -> Hosted::Stage::Cache::Output {
		Hosted::Stage::Cache::Output {
			At: String::from("file-artifact.txt"),

			Digest: Hosted::Digest::File::Fn(At).expect("artifact digest"),
		}
	}

	fn File_Artifact_Probe(
		Root: &Path,

		Input: &FileArtifactInput,

		Derived: &Hosted::Derivation::Outcome<FileArtifactOutput>,

		Identity: &Hosted::Stage::Cache::Identity,
	) -> Hosted::Stage::Cache::Probe {
		Hosted::Stage::Cache::Probe(
			&Hosted::Stage::Cache::Manager_Of(Root),
			Identity,
			|Outputs| {
				Hosted::Derivation::Verify_Stage_Outputs::<FileArtifactDomain>(
					Root,
					Input,
					&Derived.Value,
					Outputs,
				)
			},
		)
	}

	#[test]
	fn FileArtifactEmitCachesColdWarmAndExplainsChanges() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("file-artifact");

		let Root = &Temp.Root;

		let Source = Root.join("source.txt");

		std::fs::write(&Source, b"alpha").expect("write source");

		let Input =
			FileArtifactInput { Root: Root.clone(), Source: Source.clone() };

		let At = Root.join("file-artifact.txt");

		let First = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("first emit");

		assert_eq!(First.len(), 1);

		assert_eq!(First[0].Path, At);

		assert!(First[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "alpha");

		let First_Record = Captured_Stage(FileArtifactDomain::ID);

		assert_eq!(First_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(First_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

		let Marker = Read_Marker::<FileArtifactDomain>(Root, &Input);

		assert_eq!(Marker.Outputs, vec![File_Artifact_Marker_Output(&At)]);

		let Before = std::fs::metadata(&At)
			.and_then(|Each| Each.modified())
			.expect("artifact metadata");

		let Second = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("second emit");

		assert_eq!(Second.len(), 1);

		assert!(!Second[0].Changed);

		let Second_Record = Captured_Stage(FileArtifactDomain::ID);

		assert_eq!(Second_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Second_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);

		assert_eq!(
			std::fs::metadata(&At)
				.and_then(|Each| Each.modified())
				.expect("artifact metadata"),
			Before
		);

		// Input change: the source file enters the fingerprint, so the stage
		// misses with Input_Changed and rewrites the artifact.
		std::fs::write(&Source, b"beta").expect("change source");

		let Third = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("input-changed emit");

		assert_eq!(Third.len(), 1);

		assert!(Third[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

		let Third_Record = Captured_Stage(FileArtifactDomain::ID);

		assert_eq!(Third_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Third_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Input_Changed
		);

		let Machine = Machine::New();

		let Derived = Machine
			.Derive::<FileArtifactDomain>(&Input)
			.expect("derive file artifact");

		let Identity = Identity_For::<FileArtifactDomain>(&Derived, &Machine);

		let Bumped_Generator = {
			let mut Bumped = Identity.clone();

			Bumped.Generator.push_str("+next");

			Bumped
		};

		assert_eq!(
			File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Generator)
				.Why(),
			Hosted::Stage::Why_Rebuilt::Generator_Changed
		);

		let Bumped_Configuration = {
			let mut Bumped = Identity.clone();

			Bumped.Configuration_Digest.push_str("+next");

			Bumped
		};

		assert_eq!(
			File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Configuration)
				.Why(),
			Hosted::Stage::Why_Rebuilt::Configuration_Changed
		);

		let Bumped_Input = {
			let mut Bumped = Identity.clone();

			Bumped.Input_Digest.push_str("+next");

			Bumped
		};

		assert_eq!(
			File_Artifact_Probe(Root, &Input, &Derived, &Bumped_Input).Why(),
			Hosted::Stage::Why_Rebuilt::Input_Changed
		);

		// Output deletion with the verified object intact restores the file and
		// hits without emitting changed bytes.
		std::fs::remove_file(&At).expect("delete artifact");

		let Restored = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("restored emit");

		assert_eq!(Restored.len(), 1);

		assert!(!Restored[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

		assert_eq!(
			Captured_Stage(FileArtifactDomain::ID).Cache,
			Hosted::Stage::Cache_Status::Hit
		);

		// Output deletion without its object misses with Output_Missing and the
		// body rewrites the artifact.
		std::fs::remove_file(&At).expect("delete artifact again");

		let Current = Read_Marker::<FileArtifactDomain>(Root, &Input);

		let Object = Hosted::Stage::Cache::Manager_Of(Root)
			.Root()
			.join("objects")
			.join(&Current.Outputs[0].Digest);

		if Object.is_file() {
			std::fs::remove_file(&Object).expect("remove object");
		}

		let Missing = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("output-missing emit");

		assert_eq!(Missing.len(), 1);

		assert!(Missing[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

		let Missing_Record = Captured_Stage(FileArtifactDomain::ID);

		assert_eq!(Missing_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Missing_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Missing
		);

		// Output byte change without its object misses with Output_Changed and
		// the body rewrites the artifact.
		std::fs::write(&At, b"tampered\n").expect("tamper artifact");

		let Current = Read_Marker::<FileArtifactDomain>(Root, &Input);

		let Object = Hosted::Stage::Cache::Manager_Of(Root)
			.Root()
			.join("objects")
			.join(&Current.Outputs[0].Digest);

		if Object.is_file() {
			std::fs::remove_file(&Object).expect("remove object");
		}

		let Changed = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("output-changed emit");

		assert_eq!(Changed.len(), 1);

		assert!(Changed[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "beta");

		let Changed_Record = Captured_Stage(FileArtifactDomain::ID);

		assert_eq!(Changed_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Changed_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Changed
		);
	}

	#[test]
	fn FileArtifactCheckUsesCacheWithoutWritingMarkers() {
		let _Serial =
			STAGE_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

		let _Capture = Capture_Guard::Install();

		let Temp = Temp::Create("file-artifact-check");

		let Root = &Temp.Root;

		let Source = Root.join("source.txt");

		std::fs::write(&Source, b"alpha").expect("write source");

		let Input =
			FileArtifactInput { Root: Root.clone(), Source: Source.clone() };

		let At = Root.join("file-artifact.txt");

		let Cold = super::Check_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("cold check");

		assert_eq!(Cold.len(), 1);

		assert!(Cold[0].contains("stale or missing"));

		let Check_Stage = format!("{}.Check", FileArtifactDomain::ID);

		let Cold_Record = Captured_Stage(&Check_Stage);

		assert_eq!(Cold_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(Cold_Record.Why_Rebuilt, Hosted::Stage::Why_Rebuilt::Cold);

		assert_eq!(
			Hosted::Stage::Cache::Manager_Of(Root)
				.Entries()
				.into_iter()
				.filter(|Each| {
					Each.Namespace == "maintain-derivation"
						&& Each.Name == FileArtifactDomain::ID
				})
				.count(),
			0
		);

		let Emitted = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("emit");

		assert!(Emitted[0].Changed);

		let Marker = Read_Marker::<FileArtifactDomain>(Root, &Input);

		let Warm = super::Check_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("warm check");

		assert!(Warm.is_empty());

		let Warm_Record = Captured_Stage(&Check_Stage);

		assert_eq!(Warm_Record.Cache, Hosted::Stage::Cache_Status::Hit);

		assert_eq!(
			Warm_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Current
		);

		// A changed output is reported stale without writing bytes or a marker.
		std::fs::write(&At, b"tampered\n").expect("tamper artifact");

		let Stale = super::Check_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("stale check");

		assert_eq!(Stale.len(), 1);

		assert_eq!(
			std::fs::read_to_string(&At).expect("artifact"),
			"tampered\n"
		);

		let Stale_Record = Captured_Stage(&Check_Stage);

		assert_eq!(Stale_Record.Cache, Hosted::Stage::Cache_Status::Miss);

		assert_eq!(
			Stale_Record.Why_Rebuilt,
			Hosted::Stage::Why_Rebuilt::Output_Changed
		);

		assert_eq!(Read_Marker::<FileArtifactDomain>(Root, &Input), Marker);

		// The next write run restores the recorded bytes from the verified
		// object and hits.
		let Restored = super::Emit_Domain::<FileArtifactDomain>(
			Root,
			&Machine::New(),
			&Input,
		)
		.expect("restored emit");

		assert!(!Restored[0].Changed);

		assert_eq!(std::fs::read_to_string(&At).expect("artifact"), "alpha");

		assert_eq!(
			Captured_Stage(FileArtifactDomain::ID).Cache,
			Hosted::Stage::Cache_Status::Hit
		);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Domain as _,
	Emitted,
	Error,
	Finding,
	Machine,
};
use ::GeneratorRegistry::Ledger::Ledger_Row::Struct as Ledger_Row;
