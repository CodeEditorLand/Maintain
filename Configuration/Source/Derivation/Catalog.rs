//! # Derivation::Catalog: the one registry of shared compile-time domains
//!
//! ## Contract
//!
//! - `Entry { Id, Version, Description, Run }`: one registered domain; `Run`
//!   derives it through the caller's `Machine` at a repository root and returns
//!   its typed `Certificate` (key, predecessors and findings).
//! - `All()`: every domain adapter wired into Maintain: FactKeys, KnowledgeDce,
//!   ServiceGraph, FeatureMatrix, Store.Freeze.Platform, TauriSurface,
//!   BuildConfig, Nls, Provenance, RestFacts and ContributionGraph. `Ids()` and
//!   `Json()` expose the canonical generator list for provenance,
//!   generation-ledger and validator consumers.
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
//!   without artifacts (`ServiceGraph`, `BuildConfig`, `Nls`, `RestFacts`) emit
//!   and check an empty artifact list; the build-only `Store.Freeze.Platform`
//!   certificate is emitted on request but not expected in the repository, so
//!   its catalog `Check` is a no-op.
//!
//! ## Limits
//!
//! - Domains that need inputs beyond a repository root (for example NLS locale
//!   overrides) are registered with their default options; callers that need
//!   other inputs call `Machine::Derive::<Domain>` directly.
//! - Registry validation is structural (ids/versions), not a proof that every
//!   `impl Domain` in the tree is listed; the test in
//!   `Test/Derivation/Machine.rs` pins the expected id set.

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

/// One registered derivation domain.
#[derive(Clone, Copy)]
pub struct Entry {
	pub Id:&'static str,

	pub Version:&'static str,

	pub Description:&'static str,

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
pub fn Shared_Machine() -> &'static Machine {
	static SHARED:std::sync::OnceLock<Machine> = std::sync::OnceLock::new();

	SHARED.get_or_init(|| {
		Machine::With_Prelude(std::sync::Arc::new(crate::Facts::Prelude))
	})
}

/// Every registered domain id in catalog order.
pub fn Ids() -> Vec<&'static str> { All().iter().map(|Each| Each.Id).collect() }

/// Machine-readable registry projection: the canonical generator list for
/// provenance, generation-ledger and validation consumers that previously
/// kept their own hand-maintained generator tables.
pub fn Json() -> serde_json::Value {
	serde_json::json!({
		"Schema":Schema,
		"Generators":All()
			.iter()
			.map(|Each| serde_json::json!({
				"Id":Each.Id,
				"Version":Each.Version,
				"Description":Each.Description,
			}))
			.collect::<Vec<_>>(),
	})
}

fn Run_FactKeys(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::FactKeys::Domain>(
		&crate::Derivation::FactKeys::Input { Root:Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

fn Run_KnowledgeDce(
	Machine:&Machine,
	Root:&Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Derivation::KnowledgeDce::Domain>(
		&crate::Derivation::KnowledgeDce::Input { Root:Root.to_path_buf() },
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

fn Run_Nls(Machine:&Machine, Root:&Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::NlsDomain>(
		&crate::Tools::Derive::NlsInput {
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
			Id:crate::Derivation::FactKeys::Domain::ID,
			Version:crate::Derivation::FactKeys::Domain::VERSION,
			Description:"Derived SCM and language-feature key tables plus certificate",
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
			Id:crate::Derivation::KnowledgeDce::Domain::ID,
			Version:crate::Derivation::KnowledgeDce::Domain::VERSION,
			Description:"Knowledge-driven per-profile/overlay DCE plan, certificate and dispatch helper",
			Run:Run_KnowledgeDce,
			Emit:|Machine, Root| {
				Emit_Domain::<crate::Derivation::KnowledgeDce::Domain>(
					Machine,
					&crate::Derivation::KnowledgeDce::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
			Check:|Machine, Root| {
				Check_Domain::<crate::Derivation::KnowledgeDce::Domain>(
					Machine,
					&crate::Derivation::KnowledgeDce::Input {
						Root:Root.to_path_buf(),
					},
				)
			},
		},
		Entry {
			Id:crate::Derivation::ServiceGraph::Domain::ID,
			Version:crate::Derivation::ServiceGraph::Domain::VERSION,
			Description:"Static workbench DI, service bag and Tauri state graph",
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
			Id:crate::FeatureMatrix::Derive::Domain::ID,
			Version:crate::FeatureMatrix::Derive::Domain::VERSION,
			Description:"Feature/build-flag x VS Code knowledge matrix and certificate",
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
			Id:Store::Build::Freeze::Platform::Derivation::ID,
			Version:Store::Build::Freeze::Platform::Derivation::VERSION,
			Description:"Platform flag freeze for the build target and resolved environment",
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
			Id:crate::Tools::Derive::TauriSurfaceDomain::ID,
			Version:crate::Tools::Derive::TauriSurfaceDomain::VERSION,
			Description:"Tauri command/ACL/CSP/MIME surface and rendered capability artifacts",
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
			Id:crate::Tools::Derive::BuildConfigDomain::ID,
			Version:crate::Tools::Derive::BuildConfigDomain::VERSION,
			Description:"Build configuration validator rows",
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
			Id:crate::Tools::Derive::NlsDomain::ID,
			Version:crate::Tools::Derive::NlsDomain::VERSION,
			Description:"NLS artifact validation rows",
			Run:Run_Nls,
			Emit:|Machine, Root| {
				Emit_Domain::<crate::Tools::Derive::NlsDomain>(
					Machine,
					&crate::Tools::Derive::NlsInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},
			Check:|Machine, Root| {
				Check_Domain::<crate::Tools::Derive::NlsDomain>(
					Machine,
					&crate::Tools::Derive::NlsInput {
						Root:Root.to_path_buf(),

						Locale:None,

						Directories:Vec::new(),
					},
				)
			},
		},
		Entry {
			Id:<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::ID,
			Version:<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::VERSION,
			Description:"Generated-artifact provenance manifest: versions, schemas, regeneration commands and content digests",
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
			Id:crate::Derivation::RestFacts::Domain::ID,
			Version:crate::Derivation::RestFacts::Domain::VERSION,
			Description:"Rest fact snapshot derivation with freshness and auto-regeneration prelude",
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
			Id:crate::ContributionGraph::Derive::Domain::ID,
			Version:crate::ContributionGraph::Derive::Domain::VERSION,
			Description:"VS Code contribution graph with profile/feature liveness and generated tables",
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
	]
}

/// Structural validation of the registry: no empty ids/versions/descriptions,
/// no duplicate ids and no non-canonical id spelling.
pub fn Validate() -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Seen:std::collections::BTreeSet<&'static str> =
		std::collections::BTreeSet::new();

	for Each in All() {
		if Each.Id.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyId",
				"a registered derivation has an empty id",
				None,
			));
		}

		if Each.Version.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyVersion",
				format!("derivation `{}` has an empty version", Each.Id),
				Some(Each.Id),
			));
		}

		if Each.Description.is_empty() {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"EmptyDescription",
				format!("derivation `{}` has an empty description", Each.Id),
				Some(Each.Id),
			));
		}

		if !Seen.insert(Each.Id) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"DuplicateId",
				format!(
					"derivation `{}` is registered more than once",
					Each.Id
				),
				Some(Each.Id),
			));
		}

		if !Each.Id.chars().all(|Each| {
			Each.is_ascii_alphanumeric()
				|| matches!(Each, '.' | '_' | '-' | ':')
		}) {
			Findings.push(Finding::New(
				"Derivation.Catalog",
				Severity::Error,
				"InvalidId",
				format!(
					"derivation `{}` id must be ASCII letters, digits or . _ - :",
					Each.Id
				),
				Some(Each.Id),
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
		.map(|Entry| (Entry.Id, (Entry.Run)(Machine, Root)))
		.collect()
}

/// Look up one registered row by its stable domain id.
pub fn Find(Id:&str) -> Option<Entry> {
	All().into_iter().find(|Each| Each.Id == Id)
}

/// Derive every registered domain and write each domain's artifacts
/// write-if-changed through `Machine::Emit`.
pub fn Emit_All(
	Machine:&Machine,
	Root:&Path,
) -> Vec<(&'static str, Result<Vec<Emitted>, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.Id, (Entry.Emit)(Machine, Root)))
		.collect()
}

/// Derive every registered domain and report stale or missing artifact paths
/// without writing anything.
pub fn Check_All(
	Machine:&Machine,
	Root:&Path,
) -> Vec<(&'static str, Result<Vec<String>, Error>)> {
	All()
		.into_iter()
		.map(|Entry| (Entry.Id, (Entry.Check)(Machine, Root)))
		.collect()
}

/// Emit one registered domain by id; `None` when the id is not registered.
pub fn Emit_One(
	Id:&str,
	Machine:&Machine,
	Root:&Path,
) -> Option<Result<Vec<Emitted>, Error>> {
	Find(Id).map(|Entry| (Entry.Emit)(Machine, Root))
}

/// Check one registered domain by id; `None` when the id is not registered.
pub fn Check_One(
	Id:&str,
	Machine:&Machine,
	Root:&Path,
) -> Option<Result<Vec<String>, Error>> {
	Find(Id).map(|Entry| (Entry.Check)(Machine, Root))
}

/// Convenience root type for callers that hold a repository path.
pub fn Root(Path:&Path) -> PathBuf { Path.to_path_buf() }
